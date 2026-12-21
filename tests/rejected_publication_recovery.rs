use std::{env, error::Error, fs, path::PathBuf, process::Command};

use sha2::{Digest, Sha256};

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

        let original = b"{\"value\":1}\n";
        let expected = b"{ \"value\": 1 }\n";
        let configuration = root.join("biome.json");

        fs::write(&configuration, r#"{"json":{"formatter":{"expand":"always"}}}"#)?;
        fs::write(root.join("scenario.json"), original)?;
        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        let head = git(&["rev-parse", "HEAD"])?;
        let index = git(&["ls-files", "--stage"])?;
        let observed = String::from_utf8(git(&["ls-files", "--stage", "--", "scenario.json"])?)?;
        let mut observed = observed.split_whitespace();
        let mode = observed.next().ok_or("missing Git mode")?;
        let object = observed.next().ok_or("missing Git object")?;

        // Start from a persisted, already published correction. The current
        // real Biome configuration rejects its single-line representation.
        let transactions = root.join(".standardizer/transactions");
        let entry = root.join(".standardizer/prepared/000000");
        fs::create_dir_all(&transactions)?;
        fs::create_dir_all(&entry)?;
        fs::write(transactions.join("entry_count"), "1")?;
        fs::write(transactions.join("updating_versioning"), "")?;
        fs::write(entry.join("path"), "scenario.json")?;
        let digest = |content: &[u8]| -> String {
            Sha256::digest(content)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        };

        fs::write(entry.join("before.sha256"), digest(original))?;
        fs::write(entry.join("after.sha256"), digest(expected))?;
        fs::write(entry.join("versioning"), format!("validate formatted {mode} {object}"))?;

        let mut patch = Vec::new();
        for number in [0, original.len(), expected.len()] {
            patch.extend_from_slice(&u64::try_from(number)?.to_le_bytes());
        }
        patch.extend_from_slice(expected);
        fs::write(entry.join("patch"), &patch)?;
        fs::write(root.join("scenario.json"), expected)?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;

        assert!(
            !output.status.success(),
            "Expected validation rejection: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("published corrections require validation"), "{stderr}");
        assert!(transactions.join("updating_versioning").is_file());
        assert_eq!(fs::read(entry.join("patch"))?, patch);
        assert_eq!(fs::read(root.join("scenario.json"))?, expected);
        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert_eq!(git(&["show", ":scenario.json"])?, original);

        // Make the already published bytes conform without modifying them.
        fs::write(&configuration, r#"{"json":{"formatter":{"expand":"never"}}}"#)?;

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

        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert_eq!(git(&["show", ":biome.json"])?, br#"{"json":{"formatter":{"expand":"always"}}}"#);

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
