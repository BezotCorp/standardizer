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
fn concurrent_member_after_correction() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    let preparation = preparation
        .args([
            "untracked",
            "--workspace",
            "2021",
            "--crate",
            "crates/engine",
            "2021",
            "--crate",
            "crates/parser",
            "2021",
        ])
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

        for (path, content) in [
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
            (
                "crates/engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "crates/parser/Cargo.toml",
                "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"edition":"2024"}}"#,
        )?;

        let head = git(&["rev-parse", "HEAD"])?;
        let index = git(&["ls-files", "--stage"])?;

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

        let mut child = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut stderr = BufReader::new(child.stderr.take().ok_or("missing stderr")?);
        let mut trace = String::new();

        while stderr.read_line(&mut trace)? != 0 {
            if trace.contains("Git index is temporarily locked") {
                break;
            }
        }

        let waiting = trace.contains("Git index is temporarily locked");
        let versioning = root
            .join(".standardizer/transactions/updating_versioning")
            .is_file();
        let observed_index = git(&["ls-files", "--stage"])?;
        let manifest = root.join("crates/parser/Cargo.toml");
        let corrected = fs::read_to_string(&manifest)?;

        // Change the already published member manifest while Standardizer
        // is waiting to version the transaction.
        let edited = format!("{corrected}# developer\n");
        fs::write(&manifest, &edited)?;

        let holder = holder.wait_with_output()?;

        for line in stderr.lines() {
            trace.push_str(&line?);
            trace.push('\n');
        }

        let status = child.wait()?;

        assert!(
            holder.status.success(),
            "{}",
            String::from_utf8_lossy(&holder.stderr)
        );
        assert!(waiting, "{trace}");
        assert!(versioning, "Standardizer did not reach versioning");
        assert_eq!(observed_index, index);
        assert!(corrected.contains("edition.workspace = true"));
        assert!(status.success(), "{trace}");
        assert!(trace.contains("concurrent changes detected"), "{trace}");
        assert_eq!(fs::read_to_string(&manifest)?, edited);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());
        assert!(!lock.exists());
        git(&["fsck", "--full"])?;
        assert!(fs::read_to_string(root.join("Cargo.toml"))?.contains("[workspace.package]"));
        assert!(
            fs::read_to_string(root.join("crates/engine/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert!(
            fs::read_to_string(root.join("crates/parser/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert!(fs::read_to_string(root.join("crates/parser/Cargo.toml"))?.contains("# developer"));
        for path in ["crates/engine/Cargo.toml", "crates/parser/Cargo.toml"] {
            assert_eq!(
                String::from_utf8(git(&["show", &format!(":{path}")])?)?,
                fs::read_to_string(root.join(path))?
            );
        }
        assert_eq!(
            String::from_utf8(git(&["show", ":Cargo.toml"])?)?,
            fs::read_to_string(root.join("Cargo.toml"))?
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
