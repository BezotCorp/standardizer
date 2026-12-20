use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
};

#[test]
fn revalidated_rust_correction() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .args([
            "untracked",
            "--workspace",
            "2021",
            "--crate",
            "crates/engine",
            "2021",
            "--crate",
            "crates/parser",
            "2021",
        ])
        .output()?;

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
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
            (
                "crates/engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "crates/parser/Cargo.toml",
                "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"edition":"2024"}}"#,
        )?;

        let lock = root.join(".git/index.lock");

        fs::write(&lock, "")?;

        let mut child = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stderr(Stdio::piped())
            .spawn()?;
        let mut lines = BufReader::new(child.stderr.take().ok_or("missing stderr")?).lines();
        let mut stderr = String::new();

        // The corrections are written and Standardizer now waits to stage them.
        for line in lines.by_ref() {
            let line = line?;

            stderr.push_str(&line);
            stderr.push('\n');

            if line.contains("temporarily locked") {
                break;
            }
        }

        assert!(stderr.contains("temporarily locked"), "{stderr}");

        let parser = root.join("crates/parser/Cargo.toml");
        let corrected = fs::read_to_string(&parser)?;

        fs::write(&parser, format!("{corrected}# developer\n"))?;

        fs::remove_file(&lock)?;

        for line in lines {
            stderr.push_str(&line?);
            stderr.push('\n');
        }

        assert!(child.wait()?.success(), "{stderr}");
        assert!(fs::read_to_string(root.join("Cargo.toml"))?.contains("[workspace.package]"));
        assert!(
            fs::read_to_string(root.join("crates/engine/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert!(
            fs::read_to_string(root.join("crates/parser/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert!(fs::read_to_string(root.join("crates/parser/Cargo.toml"))?.contains("# developer"));
        for path in [
            "Cargo.toml",
            "crates/engine/Cargo.toml",
            "crates/parser/Cargo.toml",
        ] {
            assert_eq!(
                String::from_utf8(git(&["show", &format!(":{path}")])?)?,
                fs::read_to_string(root.join(path))?
            );
        }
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
