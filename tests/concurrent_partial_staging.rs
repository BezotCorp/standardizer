use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn concurrent_partial_staging() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare concurrent execution"])?;

        let head = git(&["rev-parse", "HEAD"])?;
        let original = fs::read(root.join("example.rs"))?;
        let original_index = git(&["show", ":example.rs"])?;

        assert_eq!(original, original_index);

        let first = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()?;

        let mut first = first;

        let intervention = (|| -> Result<(), Box<dyn Error>> {
            assert!(
                first.try_wait()?.is_none(),
                "Standardizer exited before the concurrent intervention"
            );

            fs::write(
                root.join("example.rs"),
                b"fn main() {\n    println!(\"staged\");\n}\n",
            )?;

            git(&["add", "--", "example.rs"])?;

            fs::write(
                root.join("example.rs"),
                b"fn main() {\n    println!(\"working\");\n}\n",
            )?;

            assert!(
                first.try_wait()?.is_none(),
                "Standardizer exited during the concurrent intervention"
            );

            Ok(())
        })();

        let status = first.wait()?;

        intervention?;

        assert!(status.success(), "Standardizer failed: {status}");

        assert_eq!(
            fs::read(root.join("example.rs"))?,
            b"fn main() {\n    println!(\"working\");\n}\n"
        );

        assert_eq!(
            git(&["show", ":example.rs"])?,
            b"fn main() {\n    println!(\"staged\");\n}\n"
        );

        assert_eq!(
            git(&["status", "--porcelain=v1", "--", "example.rs"])?,
            b"MM example.rs\n"
        );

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
