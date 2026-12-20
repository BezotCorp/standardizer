#![cfg(unix)]

use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn non_unicode_workspace() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .args([
            "untracked",
            "--crate",
            ".",
            "2024",
            "--crate",
            "workspace-native/engine",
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

        use std::{ffi::OsString, os::unix::ffi::OsStringExt};

        let workspace = root.join(OsString::from_vec(b"workspace-\xff".to_vec()));

        let member = workspace.join("engine");

        fs::rename(root.join("workspace-native"), &workspace)?;

        fs::write(
            workspace.join("Cargo.toml"),
            "[workspace]\nmembers = [\"*\"]\n",
        )?;

        fs::write(
            member.join("Cargo.toml"),
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;

        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"edition":"2024"}}"#,
        )?;

        // Biome cannot traverse non-UTF-8 directory names.
        // This scenario exercises Cargo topology, not Biome traversal.
        git(&[
            "rm",
            "--",
            "example.css",
            "example.gql",
            "example.graphql",
            "example.js",
            "example.json",
            "example.jsonc",
            "example.jsx",
            "example.ts",
            "example.tsx",
        ])?;
        git(&["commit", "-m", "Isolate Rust integration scenario"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");

        let corrected = fs::read_to_string(member.join("Cargo.toml"))?;

        assert!(
            corrected.contains("edition.workspace = true"),
            "{corrected}"
        );

        assert!(fs::read_to_string(workspace.join("Cargo.toml"))?.contains("[workspace.package]"));

        assert!(!root.join("workspace-\u{fffd}").exists());

        assert!(git(&["diff", "--name-only"])?.is_empty());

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
