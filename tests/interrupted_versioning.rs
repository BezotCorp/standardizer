use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[test]
fn interrupted_versioning() -> Result<(), Box<dyn Error>> {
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

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"edition":"2024"}}"#,
        )?;

        let head = git(&["rev-parse", "HEAD"])?;
        let index = git(&["ls-files", "--stage"])?;
        let protected = b"fn protected(){println!(\"developer\");}\n";
        fs::write(root.join("protected.rs"), protected)?;

        // Git itself holds the index lock until its input is closed.
        let holder = command("git")
            .args(["update-index", "--index-info"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let lock = root.join(".git/index.lock");
        let deadline = Instant::now() + Duration::from_secs(10);

        while !lock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }

        if !lock.exists() {
            let output = holder.wait_with_output()?;

            return Err(format!(
                "Git did not acquire the index lock: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }

        let mut interrupted = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let transactions = root.join(".standardizer/transactions");
        let mut stderr = BufReader::new(interrupted.stderr.take().ok_or("missing stderr")?);
        let mut trace = String::new();

        while stderr.read_line(&mut trace)? != 0 {
            if trace.contains("Git index is temporarily locked") {
                break;
            }
        }

        let waiting = trace.contains("Git index is temporarily locked");
        let versioning = transactions.join("updating_versioning").is_file();
        let killed = interrupted.kill();
        let status = interrupted.wait()?;

        // Closing stdin lets the real Git process release its own lock.
        let holder = holder.wait_with_output()?;

        assert!(
            holder.status.success(),
            "{}",
            String::from_utf8_lossy(&holder.stderr)
        );
        assert!(waiting, "{trace}");
        assert!(versioning, "Standardizer did not reach versioning");
        killed?;
        assert!(!status.success());
        assert!(transactions.join("updating_versioning").is_file());
        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert_eq!(fs::read(root.join("protected.rs"))?, protected);
        assert!(!lock.exists());

        let check = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;
        let stderr = String::from_utf8_lossy(&check.stderr);

        assert!(check.status.success(), "{stderr}");
        assert!(
            transactions.join("updating_versioning").is_file(),
            "check must not recover"
        );

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");
        assert!(
            stderr.contains("recovering the interrupted transaction"),
            "{stderr}"
        );
        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml"))?,
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
        );
        assert_eq!(
            String::from_utf8(git(&["show", ":Cargo.toml"])?)?,
            fs::read_to_string(root.join("Cargo.toml"))?
        );
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert_eq!(fs::read(root.join("protected.rs"))?, protected);
        assert!(git(&["ls-files", "--", "protected.rs"])?.is_empty());
        assert!(!lock.exists());
        git(&["fsck", "--full"])?;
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
