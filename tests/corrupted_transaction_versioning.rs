use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn corrupted_transaction_versioning() -> Result<(), Box<dyn Error>> {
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
        fs::write(transactions.join("entry_count"), "2")?;
        fs::write(transactions.join(".gitignore"), "*\n")?;
        fs::write(entry.join("path"), "Cargo.toml")?;
        fs::write(entry.join("before.sha256"), digest(before))?;
        fs::write(entry.join("after.sha256"), digest(after))?;
        fs::write(entry.join("patch"), &patch)?;
        let observed = String::from_utf8(git(&["ls-files", "--stage", "--", "Cargo.toml"])?)?;
        let mut observed = observed.split_whitespace();
        let mode = observed.next().ok_or("missing Git mode")?;
        let object = observed.next().ok_or("missing Git object")?;

        fs::write(
            entry.join("versioning"),
            format!("administered {mode} {object}"),
        )?;

        fs::write(transactions.join("transaction_persisted"), "")?;

        let second = root.join(".standardizer/prepared/000001");
        fs::create_dir_all(&second)?;

        fs::write(second.join("path"), "other.toml")?;
        fs::write(root.join("other.toml"), before)?;
        fs::write(second.join("before.sha256"), digest(before))?;
        fs::write(second.join("after.sha256"), digest(after))?;
        fs::write(second.join("patch"), &patch)?;
        fs::write(second.join("versioning"), "native 100644 invalid-object")?;

        let index = git(&["ls-files", "--stage"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success());
        assert!(
            stderr.contains("invalid versioning instructions"),
            "{stderr}"
        );
        assert_eq!(fs::read_to_string(root.join("Cargo.toml"))?, before);
        assert!(transactions.join("transaction_persisted").is_file());
        assert!(entry.is_dir());
        assert!(transactions.join("entry_count").is_file());
        assert_eq!(fs::read_to_string(root.join("other.toml"))?, before);
        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert!(second.is_dir());
        assert!(!transactions.join("applying_changes").exists());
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
