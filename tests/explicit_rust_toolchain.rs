use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn explicit_rust_toolchain() -> Result<(), Box<dyn Error>> {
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
        fs::write(root.join("example.rs"), "pub fn  engine() {}\n")?;
        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        // A standalone compiler and formatter found first in PATH must not
        // stand in for the toolchain the conventions select.
        let impostors = root.join(".git/impostors");

        fs::create_dir_all(&impostors)?;

        for tool in ["rustc", "rustfmt"] {
            let path = impostors.join(tool);

            fs::write(
                &path,
                format!(
                    "#!/bin/sh\n: > '{}'\nexit 1\n",
                    root.join(format!(".git/{tool}-used")).display()
                ),
            )?;

            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
        }

        let path = env::var_os("PATH").ok_or("Missing PATH")?;
        let mut paths = vec![impostors.clone()];

        paths.extend(env::split_paths(&path));

        let path = env::join_paths(paths)?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"version":"stable"}}"#,
        )?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", &path)
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(root.join("example.rs"))?,
            "pub fn engine() {}\n"
        );
        assert!(!root.join(".git/rustc-used").exists());
        assert!(!root.join(".git/rustfmt-used").exists());

        // The tool manager shows the Rustfmt that ran, not the impostor.
        let status = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", &path)
            .args(["tools", "status"])
            .output()?;
        let stdout = String::from_utf8_lossy(&status.stdout);

        assert!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        assert!(stdout.contains("(toolchain stable)"), "{stdout}");
        assert!(stdout.contains("source: toolchain"), "{stdout}");
        assert!(
            !stdout.contains(&impostors.display().to_string()),
            "{stdout}"
        );
        assert!(!root.join(".git/rustfmt-used").exists());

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
