#![cfg(unix)]

use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn complex_binary_correction() -> Result<(), Box<dyn Error>> {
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

        use std::os::unix::fs::PermissionsExt;

        let local = root.join("node_modules/.bin");

        fs::create_dir_all(&local)?;

        let biome = local.join("biome");

        fs::write(
            &biome,
            r#"#!/bin/sh
if [ "$1" = "--version" ]; then
    printf 'Version: 999.0.0\n'
    exit 0
fi

for argument in "$@"; do
    case "$argument" in
        --stdin-file-path=scenario.json)
            : > .git/scenario-projected
            cat >/dev/null
            cat .git/scenario-expected
            exit 0
            ;;
        --stdin-file-path=*)
            cat
            exit 0
            ;;
    esac
done

for argument in "$@"; do
    if [ "$argument" = scenario.json ]; then
        cmp -s scenario.json .git/scenario-expected || exit 1
    fi
done

exit 0
"#,
        )?;

        fs::set_permissions(&biome, fs::Permissions::from_mode(0o755))?;

        let mut original = String::from("[\n");
        let mut expected = String::from("[\n");

        for index in 0..4096 {
            original.push_str(&format!(
                "  {{\"index\":{index},\"value\":\"repeated\"}},\n"
            ));
        }

        for index in (0..4096).rev() {
            if index % 7 != 0 {
                expected.push_str(&format!(
                    "  {{\"index\":{index},\"value\":\"repeated\"}},\n"
                ));
            }

            if index % 13 == 0 {
                expected.push_str("  {\"inserted\":true},\n");
            }
        }

        original.push_str("  null\n]\n");
        expected.push_str("  null\n]\n");

        fs::write(root.join("scenario.json"), &original)?;
        fs::write(root.join(".git/scenario-expected"), &expected)?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(root.join(".git/scenario-projected").is_file());

        assert_eq!(fs::read(root.join("scenario.json"))?, expected.as_bytes());

        assert_eq!(git(&["show", ":scenario.json"])?, expected.as_bytes());

        let index = git(&["ls-files", "--stage"])?;

        fs::remove_file(root.join(".git/scenario-projected"))?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(!root.join(".git/scenario-projected").exists());

        assert_eq!(git(&["ls-files", "--stage"])?, index);

        assert_eq!(fs::read(root.join("scenario.json"))?, expected.as_bytes());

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
