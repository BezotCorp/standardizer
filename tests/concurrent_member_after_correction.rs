#![cfg(unix)]

use std::{env, error::Error, fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

#[test]
fn concurrent_member_after_correction() -> Result<(), Box<dyn Error>> {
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

        let path = env::var_os("PATH").ok_or("Missing PATH")?;

        let git_binary = env::split_paths(&path)
            .map(|directory| directory.join("git"))
            .find(|candidate| candidate.is_file())
            .ok_or("Git executable not found")?;

        let wrappers = root.join(".git/wrappers");
        let wrapper = wrappers.join("git");

        fs::create_dir(&wrappers)?;
        fs::write(
            &wrapper,
            format!(
                "#!/bin/sh\nif [ \"$1\" = hash-object ] && [ -e .standardizer/transactions/updating_versioning ] && mkdir .git/intervened 2>/dev/null; then\n\
                 echo '# developer' >> crates/parser/Cargo.toml\nfi\nexec '{}' \"$@\"\n",
                git_binary.display()
            ),
        )?;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))?;

        let mut directories = vec![wrappers];
        directories.extend(env::split_paths(&path));

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", env::join_paths(directories)?)
            .arg("fix")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(root.join(".git/intervened").is_dir());
        assert!(output.status.success(), "{stderr}");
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
                fs::read_to_string(root.join(path))?,
                "Administered manifest {path} must be fully staged"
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
