#![cfg(unix)]

use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn resume_retains_correction_lock() -> Result<(), Box<dyn Error>> {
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
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let started = Instant::now();
        let mut premature_exit = false;

        while started.elapsed() < Duration::from_millis(500) {
            if child.try_wait()?.is_some() {
                premature_exit = true;
                break;
            }

            thread::sleep(Duration::from_millis(20));
        }

        drop(lock);

        let output = child.wait_with_output()?;

        assert!(
            !premature_exit,
            "Resume did not wait for the correction lock"
        );

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        // A pending correction forces resume to perform a fresh projection.
        let transactions = root.join(".standardizer/transactions");

        fs::create_dir_all(&transactions)?;
        fs::write(transactions.join("reprojection_required"), "")?;

        let path = env::var_os("PATH").ok_or("Missing PATH")?;

        let git_binary = env::split_paths(&path)
            .map(|directory| directory.join("git"))
            .find(|candidate| candidate.is_file())
            .ok_or("Git executable not found")?
            .canonicalize()?;

        let wrappers = root.join(".git/scenario-wrappers");

        fs::create_dir_all(&wrappers)?;

        let wrapper = wrappers.join("git");

        fs::write(
            &wrapper,
            format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = ls-files ]; then\n\
                 : > .git/scenario-resume-entered\n\
                 while [ ! -f .git/scenario-resume-release ]; do sleep 0.02; done\n\
                 fi\n\
                 exec '{}' \"$@\"\n",
                git_binary.display()
            ),
        )?;

        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))?;

        let mut paths = vec![wrappers];
        paths.extend(env::split_paths(&path));

        let mut child = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", env::join_paths(paths)?)
            .arg("resume")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let started = Instant::now();
        let entered = root.join(".git/scenario-resume-entered");

        while !entered.exists() && started.elapsed() < Duration::from_secs(5) {
            if child.try_wait()?.is_some() {
                break;
            }

            thread::sleep(Duration::from_millis(20));
        }

        let observed = entered.exists();

        let competing = OpenOptions::new().read(true).write(true).open(&lock_path)?;

        let acquisition = competing.try_lock();

        let protected = matches!(acquisition, Err(std::fs::TryLockError::WouldBlock));

        drop(competing);

        fs::write(root.join(".git/scenario-resume-release"), "")?;

        let output = child.wait_with_output()?;

        assert!(observed, "Resume did not enter the recovery operation");

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(protected, "Resume released its correction lock too early");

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
