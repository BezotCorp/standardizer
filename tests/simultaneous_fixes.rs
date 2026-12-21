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
fn simultaneous_fixes() -> Result<(), Box<dyn Error>> {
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
        let tracked = git(&["ls-files", "-z"])?;
        let tracked_paths = String::from_utf8(tracked.clone())?;

        let paths: Vec<&str> = tracked_paths
            .split('\0')
            .filter(|path| !path.is_empty())
            .collect();

        let snapshot = || -> Result<_, Box<dyn Error>> {
            paths
                .iter()
                .map(|&path| fs::read(root.join(path)))
                .collect::<Result<Vec<_>, _>>()
                .map_err(Into::into)
        };

        let original = snapshot()?;
        let original_index = git(&["ls-files", "--stage"])?;

        let protected = b"fn protected(){println!(\"protected\");}\n";
        fs::write(root.join("protected.rs"), protected)?;

        let reference = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            reference.status.success(),
            "Sequential fix failed:\n{}",
            String::from_utf8_lossy(&reference.stderr),
        );

        assert_eq!(
            fs::read(root.join("example.rs"))?,
            b"fn main() {\n    println!(\"hello\");\n}\n",
        );

        assert_eq!(git(&["ls-files", "-z"])?, tracked);
        assert!(git(&["diff", "--name-only"])?.is_empty());
        assert_eq!(fs::read(root.join("protected.rs"))?, protected);

        let expected = snapshot()?;
        let expected_index = git(&["ls-files", "--stage"])?;
        let expected_status = git(&["status", "--porcelain=v1", "--untracked-files=all"])?;

        assert_ne!(original, expected);

        git(&[
            "restore",
            "--source=HEAD",
            "--staged",
            "--worktree",
            "--",
            ".",
        ])?;

        assert_eq!(snapshot()?, original);
        assert_eq!(git(&["ls-files", "--stage"])?, original_index);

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

        let mut first = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut first_stderr = BufReader::new(first.stderr.take().ok_or("missing stderr")?);
        let mut first_trace = String::new();

        while first_stderr.read_line(&mut first_trace)? != 0 {
            if first_trace.contains("Git index is temporarily locked") {
                break;
            }
        }

        let first_waiting = first_trace.contains("Git index is temporarily locked");
        let versioning = root
            .join(".standardizer/transactions/updating_versioning")
            .is_file();

        let mut second = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut second_stderr = BufReader::new(second.stderr.take().ok_or("missing stderr")?);
        let mut second_trace = String::new();

        while second_stderr.read_line(&mut second_trace)? != 0 {
            if second_trace.contains("another correction is running") {
                break;
            }
        }

        let second_waiting = second_trace.contains("another correction is running");
        let both_active = first.try_wait()?.is_none() && second.try_wait()?.is_none();

        let holder = holder.wait_with_output()?;

        for line in first_stderr.lines() {
            first_trace.push_str(&line?);
            first_trace.push('\n');
        }

        for line in second_stderr.lines() {
            second_trace.push_str(&line?);
            second_trace.push('\n');
        }

        let first_status = first.wait()?;
        let second_status = second.wait()?;

        assert!(
            holder.status.success(),
            "{}",
            String::from_utf8_lossy(&holder.stderr)
        );
        assert!(first_waiting, "{first_trace}");
        assert!(versioning, "First fix did not reach versioning");
        assert!(second_waiting, "{second_trace}");
        assert!(both_active, "The fixes did not overlap");
        assert!(first_status.success(), "{first_trace}");
        assert!(second_status.success(), "{second_trace}");
        assert!(
            second_trace.contains("correction lock acquired"),
            "{second_trace}"
        );

        let actual = snapshot()?;

        for (index, path) in paths.iter().enumerate() {
            assert_eq!(
                actual[index], expected[index],
                "Unexpected content after concurrent fixes: {path}",
            );
        }

        assert_eq!(git(&["ls-files", "-z"])?, tracked);
        assert_eq!(git(&["ls-files", "--stage"])?, expected_index);

        assert_eq!(
            git(&["status", "--porcelain=v1", "--untracked-files=all"])?,
            expected_status,
        );

        assert!(git(&["diff", "--name-only"])?.is_empty());
        assert_eq!(fs::read(root.join("protected.rs"))?, protected);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);

        git(&["fsck", "--full"])?;
        assert!(!root.join(".git/index.lock").exists());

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
