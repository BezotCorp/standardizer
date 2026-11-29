use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_formats_and_stages_eligible_file() -> Result<(), Box<dyn Error>> {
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

        let path = root.join("example.rs");
        let before = fs::read(&path)?;

        let expected = b"fn main() {\n    println!(\"hello\");\n}\n";

        assert_ne!(before.as_slice(), expected);

        let staged_before = command("git").args(["show", ":example.rs"]).output()?;

        assert!(staged_before.status.success());
        assert_eq!(staged_before.stdout, before);

        let head_before = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_before.status.success());

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(fs::read(&path)?.as_slice(), expected);

        let staged_after = command("git").args(["show", ":example.rs"]).output()?;

        assert!(staged_after.status.success());
        assert_eq!(staged_after.stdout.as_slice(), expected);

        let unstaged = command("git").args(["diff", "--", "example.rs"]).output()?;

        assert!(unstaged.status.success());
        assert!(unstaged.stdout.is_empty());

        let head_after = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_after.status.success());
        assert_eq!(head_after.stdout, head_before.stdout);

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
