use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn repeated_fixes() -> Result<(), Box<dyn Error>> {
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

        let output = fix()?;

        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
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
        let exclude = fs::read(root.join(".git/info/exclude"))?;

        let tracked = git(&["ls-files", "-z"])?;
        let mut files = Vec::new();

        for path in tracked.split(|byte| *byte == 0) {
            if path.is_empty() {
                continue;
            }

            let path = std::str::from_utf8(path)?.to_owned();
            let content = fs::read(root.join(&path))?;

            files.push((path, content));
        }

        for _ in 0..3 {
            let output = fix()?;

            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );

            assert_eq!(git(&["ls-files", "--stage"])?, index);
            assert_eq!(git(&["status", "--porcelain=v1"])?, status);

            assert_eq!(fs::read(root.join(".git/info/exclude"))?, exclude);

            for (path, content) in &files {
                assert_eq!(
                    &fs::read(root.join(path))?,
                    content,
                    "Repeated fix modified {path}"
                );
            }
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
