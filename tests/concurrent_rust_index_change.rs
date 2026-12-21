use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[test]
fn concurrent_rust_index_change() -> Result<(), Box<dyn Error>> {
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
        let parser_path = "crates/parser/Cargo.toml";
        let original_index = git(&["ls-files", "--stage", "--", parser_path])?;
        let mode = std::str::from_utf8(&original_index)?
            .split_whitespace()
            .next()
            .ok_or("missing Git mode")?;
        let developer = b"# staged by the developer\n";
        fs::write(root.join(".git/developer-content"), developer)?;
        let blob = git(&["hash-object", "-w", "--", ".git/developer-content"])?;
        let blob = std::str::from_utf8(&blob)?.trim();

        // Git itself holds the index lock until its input is closed.
        let mut holder = command("git")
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
            .stderr(Stdio::piped())
            .spawn()?;
        let mut lines = BufReader::new(child.stderr.take().ok_or("missing stderr")?).lines();
        let mut stderr = String::new();

        // The corrections are written and Standardizer now waits to stage them.
        for line in lines.by_ref() {
            let line = line?;

            stderr.push_str(&line);
            stderr.push('\n');

            if line.contains("temporarily locked") {
                break;
            }
        }

        let waiting = stderr.contains("temporarily locked");
        let parser = root.join(parser_path);
        let corrected = fs::read(&parser)?;
        let versioning = root
            .join(".standardizer/transactions/updating_versioning")
            .is_file();
        let observed_index = git(&["ls-files", "--stage", "--", parser_path])?;

        // The competing Git operation stages its own blob while it owns the
        // real index lock. The working tree remains as Standardizer wrote it.
        writeln!(
            holder.stdin.as_mut().ok_or("missing Git stdin")?,
            "{mode} {blob}\t{parser_path}"
        )?;
        let holder = holder.wait_with_output()?;

        for line in lines {
            stderr.push_str(&line?);
            stderr.push('\n');
        }

        let status = child.wait()?;

        assert!(
            holder.status.success(),
            "{}",
            String::from_utf8_lossy(&holder.stderr)
        );
        assert!(waiting, "{stderr}");
        assert!(versioning, "Standardizer did not reach versioning");
        assert_eq!(observed_index, original_index);
        assert!(status.success(), "{stderr}");
        assert!(stderr.contains("skipping changed file"), "{stderr}");
        assert_eq!(fs::read(&parser)?, corrected);
        assert!(std::str::from_utf8(&corrected)?.contains("edition.workspace = true"));
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert!(!lock.exists());
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());
        git(&["fsck", "--full"])?;
        assert_eq!(
            String::from_utf8(git(&["show", ":crates/parser/Cargo.toml"])?)?,
            "# staged by the developer\n"
        );
        for path in ["Cargo.toml", "crates/engine/Cargo.toml"] {
            assert_eq!(
                String::from_utf8(git(&["show", &format!(":{path}")])?)?,
                fs::read_to_string(root.join(path))?
            );
        }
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
