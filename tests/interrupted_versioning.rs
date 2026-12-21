use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use crate::simulators;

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

        let path = env::var_os("PATH").ok_or("Missing PATH")?;
        let git_binary = env::split_paths(&path)
            .map(|directory| directory.join(format!("git{}", env::consts::EXE_SUFFIX)))
            .find(|candidate| candidate.is_file())
            .ok_or("Git executable not found")?;
        let wrappers = root.join(".git/wrappers");
        fs::create_dir(&wrappers)?;

        // Holds the first staging operation until the test has killed
        // Standardizer, so that the interruption happens exactly there.
        simulators::compile(
            include_str!("simulators/git_interceptor.rs"),
            &root.join(".git/simulations"),
            &wrappers.join(format!("git{}", env::consts::EXE_SUFFIX)),
        )?;

        let mut directories = vec![wrappers];
        directories.extend(env::split_paths(&path));

        let index = git(&["ls-files", "--stage"])?;
        let mut interrupted = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", env::join_paths(directories)?)
            .env("SIMULATED_GIT_REAL", &git_binary)
            .env("SIMULATED_GIT_TRIGGER", "add")
            .env("SIMULATED_GIT_MARKER", ".git/intervened")
            .env("SIMULATED_GIT_EFFECT", "hold")
            .env("SIMULATED_GIT_RELEASE", ".git/release")
            .arg("fix")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let transactions = root.join(".standardizer/transactions");

        let deadline = Instant::now() + Duration::from_secs(30);

        while !root.join(".git/intervened").exists() && Instant::now() < deadline {
            assert!(
                interrupted.try_wait()?.is_none(),
                "Standardizer finished before staging started"
            );

            thread::sleep(Duration::from_millis(10));
        }

        assert!(
            root.join(".git/intervened").is_dir(),
            "Standardizer did not start staging"
        );

        interrupted.kill()?;

        let status = interrupted.wait()?;

        fs::write(root.join(".git/release"), "")?;

        assert!(!status.success());
        assert!(transactions.join("updating_versioning").is_file());
        assert_eq!(git(&["ls-files", "--stage"])?, index);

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
