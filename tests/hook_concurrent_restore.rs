use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn hook_concurrent_restore() -> Result<(), Box<dyn Error>> {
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

        let original = fs::read(root.join("example.rs"))?;

        let staged = b"fn main(){println!(\"staged\");}\n";

        fs::write(root.join("example.rs"), staged)?;
        git(&["add", "--", "example.rs"])?;

        let hook = root.join(".git/test-hooks/pre-commit");

        fs::write(
            &hook,
            r#"#!/bin/sh
set -eu
root=$(git rev-parse --show-toplevel)
cd "$root"
git_dir=$(git rev-parse --absolute-git-dir)
printf 'started\n' > "$git_dir/standardizer-trace"
result=0
"$STANDARDIZER_TEST_BINARY" fix || result=$?
printf 'finished:%s\n' "$result" >> "$git_dir/standardizer-trace"
exit "$result"
"#,
        )?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755))?;
        }

        let commit = command("git")
            .args(["commit", "-m", "Developer commit"])
            .env(
                "STANDARDIZER_TEST_BINARY",
                env!("CARGO_BIN_EXE_standardizer"),
            )
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let trace = root.join(".git/standardizer-trace");

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);

        while !trace.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }

        let hook_reached = trace.exists();

        let operation = command("git")
            .args(["restore", "--", "example.rs"])
            .output()?;

        let commit = commit.wait_with_output()?;

        assert!(hook_reached, "Pre-commit hook was not reached");

        println!("Commit status: {}", commit.status);
        println!("{}", String::from_utf8_lossy(&commit.stdout));
        println!("{}", String::from_utf8_lossy(&commit.stderr));

        println!("Concurrent Git status: {}", operation.status);
        println!("{}", String::from_utf8_lossy(&operation.stderr));

        println!("Hook trace: {}", fs::read_to_string(&trace)?);

        git(&["fsck", "--full"])?;

        assert!(!root.join(".git/index.lock").exists());

        assert_eq!(fs::read(root.join("protected.rs"))?, protected);

        assert!(git(&["ls-files", "--", "protected.rs"])?.is_empty());

        let formatted_original = b"fn main() {\n    println!(\"hello\");\n}\n";

        let formatted_staged = b"fn main() {\n    println!(\"staged\");\n}\n";

        let disk = fs::read(root.join("example.rs"))?;
        let index = git(&["show", ":example.rs"])?;

        assert!(
            disk == original
                || disk == staged
                || disk == formatted_original
                || disk == formatted_staged,
            "Unexpected working tree content"
        );

        assert!(
            index == original
                || index == staged
                || index == formatted_original
                || index == formatted_staged,
            "Unexpected index content"
        );

        println!(
            "Final status:\n{}",
            String::from_utf8_lossy(&git(&["status", "--porcelain=v1"])?)
        );

        println!(
            "Final HEAD:\n{}",
            String::from_utf8_lossy(&git(&["rev-parse", "HEAD"])?)
        );

        if commit.status.success() {
            assert_ne!(git(&["rev-parse", "HEAD"])?, head);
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
