use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn concurrent_git_add() -> Result<(), Box<dyn Error>> {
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

        let head = git(&["rev-parse", "HEAD"])?;

        let protected = b"fn protected(){println!(\"developer\");}\n";

        fs::write(root.join("protected.rs"), protected)?;

        let mut standardizer = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let active = standardizer.try_wait()?.is_none();

        let operation = command("git")
            .args(["add", "--", "protected.rs"])
            .output()?;

        let output = standardizer.wait_with_output()?;

        assert!(active, "Standardizer finished before intervention");

        println!("Standardizer status: {}", output.status);
        println!("{}", String::from_utf8_lossy(&output.stdout));
        println!("{}", String::from_utf8_lossy(&output.stderr));

        git(&["fsck", "--full"])?;

        assert!(!root.join(".git/index.lock").exists());

        println!("Concurrent Git status: {}", operation.status);
        println!("{}", String::from_utf8_lossy(&operation.stderr));

        if !operation.status.success() {
            let stderr = String::from_utf8_lossy(&operation.stderr);

            assert!(
                stderr.contains("index.lock") || stderr.contains("cannot lock ref"),
                "Unexpected Git failure: {stderr}"
            );
        }

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);

            assert!(
                stderr.contains("index.lock") && stderr.contains("File exists"),
                "Unexpected Standardizer failure: {stderr}"
            );
        }

        let disk = fs::read(root.join("protected.rs"))?;

        let formatted = b"fn protected() {\n    println!(\"developer\");\n}\n";

        if operation.status.success() {
            assert!(disk == protected || disk == formatted);

            assert_eq!(git(&["show", ":protected.rs"])?, disk);
        } else {
            assert_eq!(disk, protected);

            assert!(git(&["ls-files", "--", "protected.rs"])?.is_empty());
        }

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
