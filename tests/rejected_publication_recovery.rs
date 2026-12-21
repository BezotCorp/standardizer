use std::{env, error::Error, fs, path::PathBuf, process::Command};

use crate::simulators;

#[test]
fn rejected_publication_recovery() -> Result<(), Box<dyn Error>> {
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
            include_str!("simulators/biome_rejection.rs"),
            &root.join(".git/simulations"),
            &local.join(format!("biome{}", env::consts::EXE_SUFFIX)),
        )?;

        let original = b"{\"value\":1}\n";
        let expected = b"{\"value\": 1}\n";

        fs::write(root.join("scenario.json"), original)?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            !output.status.success(),
            "Expected validation rejection: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(root.join(".git/scenario-projected").is_file());

        assert!(
            root.join(".git/scenario-validation-rejected").is_file(),
            "The projected correction did not reach validation"
        );

        assert_eq!(git(&["show", ":scenario.json"])?, original);

        fs::write(root.join(".git/scenario-validation-allowed"), "")?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(
            !String::from_utf8_lossy(&output.stderr).contains("evaluating recovered files again")
        );
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());
        assert_eq!(fs::read(root.join("scenario.json"))?, expected);
        assert_eq!(git(&["show", ":scenario.json"])?, expected);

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
