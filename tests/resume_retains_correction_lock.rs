use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
};

#[test]
fn resume_retains_correction_lock() -> Result<(), Box<dyn Error>> {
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

        use std::{
            fs::OpenOptions,
            thread,
            time::{Duration, Instant},
        };

        git(&["commit", "-m", "Prepare integration scenario"])?;

        let lock_path = root.join(".git/standardizer-fix.lock");

        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;

        lock.lock()?;

        let mut child = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let stderr = child.stderr.take().ok_or("missing stderr")?;
        let (ready, waiting) = std::sync::mpsc::channel();

        let reader = thread::spawn(move || {
            let mut trace = String::new();

            for line in BufReader::new(stderr).lines() {
                let line = line?;

                if line.contains("another correction is running") {
                    let _ = ready.send(());
                }

                trace.push_str(&line);
                trace.push('\n');
            }

            Ok::<_, std::io::Error>(trace)
        });

        let observed = waiting.recv_timeout(Duration::from_secs(10)).is_ok();
        let active = child.try_wait()?.is_none();

        drop(lock);

        let status = child.wait()?;
        let trace = reader.join().map_err(|_| "stderr reader panicked")??;

        assert!(observed, "Resume did not wait for the correction lock: {trace}");
        assert!(active, "Resume finished while the correction lock was held");
        assert!(status.success(), "{trace}");

        // A pending correction forces resume to perform a fresh projection.
        let transactions = root.join(".standardizer/transactions");

        fs::create_dir_all(&transactions)?;
        fs::write(transactions.join("reprojection_required"), "")?;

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
            .arg("resume")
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
        let versioning = transactions.join("updating_versioning").is_file();
        let indexed = git(&["ls-files", "--stage"])?;
        let competing = OpenOptions::new().read(true).write(true).open(&lock_path)?;
        let acquisition = competing.try_lock();
        let protected = matches!(acquisition, Err(std::fs::TryLockError::WouldBlock));

        drop(competing);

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
        assert!(versioning, "Resume did not reach versioning");
        assert!(protected, "Resume released its correction lock too early");
        assert!(status.success(), "{trace}");
        assert_eq!(indexed, index);
        let expected = b"fn main() {\n    println!(\"hello\");\n}\n";
        assert_eq!(fs::read(root.join("example.rs"))?, expected);
        assert_eq!(git(&["show", ":example.rs"])?, expected);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert!(!transactions.exists());
        assert!(!root.join(".standardizer/prepared").exists());
        assert!(!lock.exists());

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
