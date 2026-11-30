use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
};

#[test]
fn simultaneous_check_and_fix() -> Result<(), Box<dyn Error>> {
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

        let fix = || {
            command(env!("CARGO_BIN_EXE_standardizer"))
                .arg("fix")
                .output()
        };

        git(&["commit", "-m", "Prepare integration scenario"])?;

        let head = git(&["rev-parse", "HEAD"])?;

        let checker = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let checker = thread::spawn(move || checker.wait_with_output());

        let correction = fix();

        let check = checker.join().expect("Checker thread panicked")?;
        let correction = correction?;

        assert!(
            check.status.success() || check.status.code() == Some(1),
            "Unexpected check termination: {}\nstdout:\n{}\nstderr:\n{}",
            check.status,
            String::from_utf8_lossy(&check.stdout),
            String::from_utf8_lossy(&check.stderr)
        );

        assert!(
            correction.status.success(),
            "{}",
            String::from_utf8_lossy(&correction.stderr)
        );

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
