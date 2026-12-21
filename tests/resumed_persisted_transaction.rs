use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn resumed_persisted_transaction() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    let preparation = preparation
        .args(["untracked", "--crate", ".", "2018"])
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

        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2018\"\n\n[workspace]\n",
        )?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        let before = "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2018\"\n\n[workspace]\n";
        let after = "# a\n[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n";
        let edition = before.find("2018").ok_or("missing edition")?;
        let mut patch = Vec::new();

        for (offset, removed, inserted) in [(0, 0, "# a\n"), (edition, 4, "2024")] {
            for number in [offset, removed, inserted.len()] {
                patch.extend_from_slice(&u64::try_from(number)?.to_le_bytes());
            }

            patch.extend_from_slice(inserted.as_bytes());
        }

        let digest = |content: &str| -> String {
            Sha256::digest(content.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        };
        use std::io::Write;

        let mut exclude = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join(".git/info/exclude"))?;

        writeln!(
            exclude,
            "\n!/.standardizer/\n/.standardizer/*\n!/.standardizer/team.json"
        )?;

        drop(exclude);

        let transactions = root.join(".standardizer/transactions");
        let entry = root.join(".standardizer/prepared/000000");

        fs::create_dir_all(&transactions)?;
        fs::create_dir_all(&entry)?;
        fs::write(transactions.join("entry_count"), "1")?;
        fs::write(entry.join("path"), "Cargo.toml")?;
        fs::write(entry.join("before.sha256"), digest(before))?;
        fs::write(entry.join("after.sha256"), digest(after))?;
        fs::write(entry.join("patch"), patch)?;
        let observed = String::from_utf8(git(&["ls-files", "--stage", "--", "Cargo.toml"])?)?;
        let mut observed = observed.split_whitespace();
        let mode = observed.next().ok_or("missing Git mode")?;
        let object = observed.next().ok_or("missing Git object")?;

        fs::write(
            entry.join("versioning"),
            format!("administered {mode} {object}"),
        )?;

        fs::write(transactions.join("transaction_persisted"), "")?;

        let status = git(&["status", "--porcelain=v1", "--untracked-files=all"])?;

        assert!(
            status.is_empty(),
            "the transaction storage must not be visible to Git"
        );

        let original_index = git(&["ls-files", "--stage"])?;
        let original_head = git(&["rev-parse", "HEAD"])?;

        for unexpected in [entry.join("personal.txt"), transactions.join("personal.txt")] {
            fs::write(&unexpected, "personal data")?;

            let output = command(env!("CARGO_BIN_EXE_standardizer"))
                .arg("resume")
                .output()?;
            let stderr = String::from_utf8_lossy(&output.stderr);

            assert!(!output.status.success(), "{stderr}");
            assert!(stderr.contains("unexpected transaction data"), "{stderr}");
            assert_eq!(fs::read_to_string(&unexpected)?, "personal data");
            assert_eq!(fs::read_to_string(root.join("Cargo.toml"))?, before);
            assert_eq!(git(&["ls-files", "--stage"])?, original_index);
            assert_eq!(git(&["rev-parse", "HEAD"])?, original_head);
            assert!(transactions.join("transaction_persisted").is_file());
            assert!(!transactions.join("applying_changes").exists());
            assert_eq!(fs::read_to_string(entry.join("after.sha256"))?, digest(after));

            fs::remove_file(unexpected)?;
        }

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");
        assert_eq!(fs::read_to_string(root.join("Cargo.toml"))?, after);
        assert_eq!(
            String::from_utf8(git(&["show", ":Cargo.toml"])?)?,
            fs::read_to_string(root.join("Cargo.toml"))?
        );
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());
        assert!(
            git(&[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--",
                ".standardizer/transactions"
            ])?
            .is_empty()
        );

        let index = git(&["ls-files", "--stage"])?;

        let again = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&again.stderr);

        assert!(again.status.success(), "{stderr}");
        assert_eq!(git(&["ls-files", "--stage"])?, index);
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
