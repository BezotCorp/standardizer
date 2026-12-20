use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn resume_without_transaction() -> Result<(), Box<dyn Error>> {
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
        let source = "pub fn  engine() {}\n";

        fs::write(root.join("example.rs"), source)?;
        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        // Without an interrupted transaction, resume succeeds and corrects
        // nothing.
        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read_to_string(root.join("example.rs"))?, source);
        assert!(!root.join(".standardizer").exists());

        // A pending deletion pass must not format unrelated tracked files.
        let transactions = root.join(".standardizer/transactions");

        fs::create_dir_all(&transactions)?;
        fs::write(transactions.join("deletions_required"), "")?;
        fs::remove_file(root.join("example.rs"))?;
        let other = "pub fn  unrelated() {}\n";
        fs::write(root.join("unrelated.rs"), other)?;
        git(&["add", "--", "unrelated.rs"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read_to_string(root.join("unrelated.rs"))?, other);
        assert!(git(&["ls-files", "--", "example.rs"])?.is_empty());
        assert!(!transactions.exists());

        fs::write(root.join("example.rs"), source)?;
        git(&["add", "--", "example.rs"])?;
        git(&["rm", "-f", "--", "unrelated.rs"])?;

        // Markers of several phases may coexist after an interruption: the
        // most advanced governs. Before `transaction_persisted` nothing was
        // modified, so the preparation is computed again, which resume then
        // completes exactly as fix would.
        let transactions = root.join(".standardizer/transactions");

        fs::create_dir_all(&transactions)?;

        for marker in [
            "preparing_in_memory",
            "prepared_in_memory",
            "persisting_transaction",
        ] {
            fs::write(transactions.join(marker), "")?;
        }

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");
        assert!(
            stderr.contains("recovering the interrupted transaction (persisting_transaction)"),
            "{stderr}"
        );
        assert!(stderr.contains("will be recomputed"), "{stderr}");
        assert_eq!(
            fs::read_to_string(root.join("example.rs"))?,
            "pub fn engine() {}\n"
        );
        assert_eq!(
            String::from_utf8(git(&["show", ":example.rs"])?)?,
            "pub fn engine() {}\n"
        );
        assert!(!transactions.exists());

        // Nothing is left to complete: resume is idle again.
        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");
        assert!(
            !stderr.contains("evaluating recovered files again"),
            "{stderr}"
        );

        let orphan = root.join(".standardizer/prepared/000000");

        fs::create_dir_all(&orphan)?;
        fs::write(orphan.join("path"), "personal")?;

        let result = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;

        assert!(!result.status.success());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("transaction data without a phase")
        );
        assert_eq!(fs::read_to_string(orphan.join("path"))?, "personal");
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
