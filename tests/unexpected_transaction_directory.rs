use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn unexpected_transaction_directory() -> Result<(), Box<dyn Error>> {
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

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        git(&["add", "--all"])?;
        git(&[
            "commit",
            "--allow-empty",
            "-m",
            "Establish conforming baseline",
        ])?;

        let index = git(&["ls-files", "--stage"])?;
        let manifest = fs::read(root.join("Cargo.toml"))?;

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
        let unexpected = root.join(".standardizer/prepared/personal");

        fs::create_dir_all(&transactions)?;
        fs::create_dir_all(&entry)?;
        fs::create_dir_all(&unexpected)?;

        fs::write(transactions.join(".gitignore"), "*\\n")?;
        fs::write(transactions.join("persisting_transaction"), "")?;
        fs::write(entry.join("path"), "Cargo.toml")?;
        fs::write(unexpected.join("personal.txt"), "personal data")?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success());
        assert!(
            stderr.contains("invalid transaction entry number"),
            "{stderr}"
        );

        assert_eq!(fs::read_to_string(entry.join("path"))?, "Cargo.toml");
        assert_eq!(
            fs::read_to_string(unexpected.join("personal.txt"))?,
            "personal data"
        );
        assert!(transactions.join("persisting_transaction").is_file());
        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert_eq!(fs::read(root.join("Cargo.toml"))?, manifest);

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
