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
fn simultaneous_check_and_fix() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare integration scenario"])?;

        let head = git(&["rev-parse", "HEAD"])?;
        let original_index = git(&["ls-files", "--stage"])?;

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

        let mut correction = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut stderr = BufReader::new(correction.stderr.take().ok_or("missing stderr")?);
        let mut trace = String::new();

        while stderr.read_line(&mut trace)? != 0 {
            if trace.contains("Git index is temporarily locked") {
                break;
            }
        }

        let waiting = trace.contains("Git index is temporarily locked");
        let phase = root.join(".standardizer/transactions/updating_versioning");
        let versioning = phase.is_file();
        let disk_before = fs::read(root.join("example.rs"))?;
        let index_before = git(&["ls-files", "--stage"])?;

        // Check runs while fix is blocked at versioning, not just after spawn.
        let check = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;
        let active = correction.try_wait()?.is_none();
        let phase_preserved = phase.is_file();
        let disk_after = fs::read(root.join("example.rs"))?;
        let index_after = git(&["ls-files", "--stage"])?;

        let holder = holder.wait_with_output()?;

        for line in stderr.lines() {
            trace.push_str(&line?);
            trace.push('\n');
        }

        let status = correction.wait()?;

        assert!(
            holder.status.success(),
            "{}",
            String::from_utf8_lossy(&holder.stderr)
        );
        assert!(waiting, "{trace}");
        assert!(versioning, "Fix did not reach versioning");
        assert!(phase_preserved, "Check changed the recovery phase");
        assert!(active, "Fix finished before check");
        assert_eq!(disk_before, b"fn main() {\n    println!(\"hello\");\n}\n");
        assert_eq!(disk_before, disk_after);
        assert_eq!(index_before, original_index);
        assert_eq!(index_after, index_before);
        assert!(
            check.status.success() || check.status.code() == Some(1),
            "Unexpected check termination: {}\nstdout:\n{}\nstderr:\n{}",
            check.status,
            String::from_utf8_lossy(&check.stdout),
            String::from_utf8_lossy(&check.stderr)
        );
        assert!(status.success(), "{trace}");
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());
        assert!(!lock.exists());

        assert_eq!(
            fs::read(root.join("example.rs"))?,
            b"fn main() {\n    println!(\"hello\");\n}\n"
        );

        assert_eq!(
            git(&["show", ":example.rs"])?,
            fs::read(root.join("example.rs"))?
        );

        let index = git(&["ls-files", "--stage"])?;
        let status = git(&["status", "--porcelain=v1"])?;

        let verification = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;

        assert!(
            verification.status.success(),
            "{}",
            String::from_utf8_lossy(&verification.stderr)
        );

        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert_eq!(git(&["status", "--porcelain=v1"])?, status);

        assert_eq!(git(&["rev-parse", "HEAD"])?, head);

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
