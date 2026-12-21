use std::{env, error::Error, fs, path::PathBuf, process::Command};

use crate::simulators;

#[test]
fn complex_binary_correction() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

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

        let local = root.join("node_modules/.bin");

        fs::create_dir_all(&local)?;

        simulators::compile(
            include_str!("simulators/biome_projection.rs"),
            &root.join(".git/simulations"),
            &local.join(format!("biome{}", env::consts::EXE_SUFFIX)),
        )?;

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
