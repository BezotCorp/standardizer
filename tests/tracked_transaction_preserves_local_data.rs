use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn tracked_transaction_preserves_local_data() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare integration scenario"])?;

        let transactions = root.join(".standardizer/transactions");
        let prepared = root.join(".standardizer/prepared/000000");

        fs::create_dir_all(&transactions)?;
        fs::create_dir_all(&prepared)?;

        fs::write(transactions.join("persisting_transaction"), "")?;

        git(&[
            "add",
            "-f",
            "--",
            ".standardizer/transactions/persisting_transaction",
        ])?;

        git(&["commit", "-m", "Import foreign transaction storage"])?;

        let personal = prepared.join("personal.txt");

        fs::write(&personal, "personal data")?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;

        println!("{}", String::from_utf8_lossy(&output.stderr));

        assert_eq!(
            fs::read(&personal).ok().as_deref(),
            Some(b"personal data".as_slice()),
            "Recovery removed unrelated local data"
        );

        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{stderr}");
        assert!(stderr.contains("local storage overlaps HEAD"), "{stderr}");

        let again = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(!again.status.success());
        assert!(String::from_utf8_lossy(&again.stderr).contains("local storage overlaps HEAD"));
        assert_eq!(
            fs::read_to_string(transactions.join("persisting_transaction"))?,
            ""
        );

        // Untracking is mandatory and leaves contents on disk; Git still
        // holds the versioned copy in its history.
        let tracked = git(&["ls-files", "--", ".standardizer"])?;

        assert!(tracked.is_empty(), "{}", String::from_utf8_lossy(&tracked));
        assert!(
            fs::read_to_string(root.join(".git/info/exclude"))?
                .contains("/.standardizer/*\n!/.standardizer/team.json\n")
        );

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
