use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn concurrent_git_rebase() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare integration scenario"])?;

        git(&["switch", "-c", "alternative"])?;

        let incoming = b"fn incoming() {}\n";

        fs::write(root.join("incoming.rs"), incoming)?;

        git(&["add", "--", "incoming.rs"])?;
        git(&["commit", "-m", "Incoming change"])?;

        git(&["switch", "main"])?;

        let developer = b"fn developer() {}\n";

        fs::write(root.join("developer.rs"), developer)?;

        git(&["add", "--", "developer.rs"])?;
        git(&["commit", "-m", "Developer change"])?;

        let previous = String::from_utf8(git(&["rev-parse", "HEAD"])?)?;

        let mut standardizer = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let active = standardizer.try_wait()?.is_none();

        let operation = command("git").args(["rebase", "alternative"]).output()?;

        let output = standardizer.wait_with_output()?;

        assert!(active, "Standardizer finished before intervention");

        println!("Standardizer status: {}", output.status);
        println!("{}", String::from_utf8_lossy(&output.stdout));
        println!("{}", String::from_utf8_lossy(&output.stderr));

        git(&["fsck", "--full"])?;

        assert!(!root.join(".git/index.lock").exists());

        println!("Rebase status: {}", operation.status);
        println!("{}", String::from_utf8_lossy(&operation.stdout));
        println!("{}", String::from_utf8_lossy(&operation.stderr));

        let reference = format!("{}:developer.rs", previous.trim());

        assert_eq!(git(&["show", &reference])?, developer);

        assert_eq!(git(&["show", "alternative:incoming.rs"])?, incoming);

        if operation.status.success() {
            assert_eq!(fs::read(root.join("developer.rs"))?, developer);

            assert_eq!(fs::read(root.join("incoming.rs"))?, incoming);

            assert_eq!(git(&["show", "HEAD:developer.rs"])?, developer);

            assert_eq!(git(&["show", "HEAD:incoming.rs"])?, incoming);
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
