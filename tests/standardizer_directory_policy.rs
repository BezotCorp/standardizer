use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn standardizer_directory_policy() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation.arg("tracked").output()?;

    assert!(
        preparation.status.success(),
        "{}",
        String::from_utf8_lossy(&preparation.stderr)
    );

    let root = PathBuf::from(String::from_utf8(preparation.stdout)?.trim());

    assert_eq!(
        root.canonicalize()?.parent(),
        Some(env::temp_dir().canonicalize()?.as_path())
    );

    assert!(
        root.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("standardizer-test-"))
    );

    assert!(root.join(".git").is_dir());

    let result = std::panic::catch_unwind(|| -> Result<(), Box<dyn Error>> {
        let command = |executable: &str| {
            let mut command = Command::new(executable);
            command.current_dir(&root);

            for (key, _) in env::vars_os() {
                if key.to_string_lossy().starts_with("GIT_") {
                    command.env_remove(key);
                }
            }

            command.env("GIT_CONFIG_NOSYSTEM", "1");
            command.env("GIT_CONFIG_GLOBAL", root.join(".git/test-global-config"));
            command.env("LC_ALL", "C");

            command
        };

        let git = |args: &[&str]| -> Result<Vec<u8>, Box<dyn Error>> {
            let output = command("git").args(args).output()?;

            assert!(
                output.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );

            Ok(output.stdout)
        };
        for (path, content) in [
            (".gitignore", "/target\n"),
            (
                ".standardizer/team.json",
                "{\"rust\":{\"toolchain\":\"stable\"}}",
            ),
            (".standardizer/dev.json", "{}"),
            (
                ".standardizer/projection/0/rustfmt.toml",
                "edition = \"2021\"\n",
            ),
        ] {
            let path = root.join(path);

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }

            fs::write(path, content)?;
        }

        git(&["add", "--all", "--force"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;
        fs::write(root.join(".git/info/exclude"), "# foreign\n*.log\n")?;

        // Neither an invalid team configuration nor anything the local files
        // hold prevents them from leaving the index, with their content kept.
        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{stderr}");
        assert!(
            stderr.contains("unknown configuration property 'rust.toolchain'"),
            "{stderr}"
        );
        assert_eq!(
            String::from_utf8(git(&["ls-files", "--", ".standardizer"])?)?,
            ".standardizer/team.json\n"
        );
        assert_eq!(
            fs::read_to_string(root.join(".standardizer/dev.json"))?,
            "{}"
        );
        assert_eq!(
            fs::read_to_string(root.join(".standardizer/projection/0/rustfmt.toml"))?,
            "edition = \"2021\"\n"
        );

        // The rules are appended once, after foreign rules left as they are.
        let rules = "!/.standardizer/\n/.standardizer/*\n!/.standardizer/team.json\n";

        assert_eq!(
            fs::read_to_string(root.join(".git/info/exclude"))?,
            format!("# foreign\n*.log\n{rules}")
        );

        // Projection must leave pre-existing data alone.
        fs::write(
            root.join(".standardizer/team.json"),
            "{\"rust\":{\"version\":\"stable\"}}",
        )?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(root.join(".gitignore"))?,
            format!("/target\n{rules}")
        );
        assert_eq!(
            fs::read_to_string(root.join(".git/info/exclude"))?,
            format!("# foreign\n*.log\n{rules}")
        );
        assert_eq!(
            fs::read_to_string(root.join(".standardizer/projection/0/rustfmt.toml"))?,
            "edition = \"2021\"\n"
        );

        let mut pending = vec![root.join(".standardizer")];

        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(directory)? {
                let entry = entry?;

                assert_ne!(
                    entry.file_name(),
                    ".gitignore",
                    "{}",
                    entry.path().display()
                );

                if entry.file_type()?.is_dir() {
                    pending.push(entry.path());
                }
            }
        }

        let ignored = command("git")
            .args([
                "check-ignore",
                "--no-index",
                "--",
                ".standardizer/team.json",
            ])
            .output()?;

        assert!(!ignored.status.success(), "team.json must remain shareable");

        Ok(())
    });

    let cleanup = fs::remove_dir_all(&root);

    match result {
        Ok(result) => {
            cleanup?;
            result
        }
        Err(payload) => {
            if let Err(error) = cleanup {
                eprintln!("Repository cleanup failed: {error}");
            }

            std::panic::resume_unwind(payload)
        }
    }
}
