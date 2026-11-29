use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn directory_replacement() -> Result<(), Box<dyn Error>> {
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

        let original = git(&["show", ":example.rs"])?;

        fs::remove_file(root.join("example.rs"))?;
        fs::create_dir(root.join("example.rs"))?;

        fs::write(
            root.join("example.rs/protected.rs"),
            b"fn main(){println!(\"protected\");}\n",
        )?;

        let output = fix()?;

        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(root.join("example.rs").is_dir());

        assert_eq!(
            fs::read(root.join("example.rs/protected.rs"))?,
            b"fn main(){println!(\"protected\");}\n"
        );

        assert_eq!(git(&["show", ":example.rs"])?, original);

        assert!(git(&["ls-files", "--", "example.rs/protected.rs"])?.is_empty());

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
