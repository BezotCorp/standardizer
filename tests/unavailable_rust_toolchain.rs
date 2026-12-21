use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn unavailable_rust_toolchain() -> Result<(), Box<dyn Error>> {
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

        for (path, content) in [
            (
                "Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2018\"\n\n[workspace]\n",
            ),
            ("src/lib.rs", "pub fn  engine() {}\n"),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"version":"1.31.7"}}"#,
        )?;

        let rustup_home = root.join(".git/isolated-rustup");
        fs::create_dir(&rustup_home)?;

        let head = git(&["rev-parse", "HEAD"])?;
        let indexed_source = git(&["show", ":src/lib.rs"])?;

        // The failed fix leaves a pending reprojection. Resume must report
        // the same unavailable required toolchain, not silently succeed.
        for intent in ["check", "fix", "resume"] {
            let output = command(env!("CARGO_BIN_EXE_standardizer"))
                .env("RUSTUP_HOME", &rustup_home)
                .env("RUSTUP_AUTO_INSTALL", "0")
                .arg(intent)
                .output()?;
            let stderr = String::from_utf8_lossy(&output.stderr);

            assert!(!output.status.success(), "{intent}: {stderr}");
            assert!(
                stderr.contains("Rustfmt is unavailable")
                    && stderr.contains("toolchain 1.31.7"),
                "{intent}: {stderr}"
            );
            assert_eq!(
                fs::read_to_string(root.join("src/lib.rs"))?,
                "pub fn  engine() {}\n"
            );
            assert_eq!(git(&["show", ":src/lib.rs"])?, indexed_source);
            assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        }

        let toolchains = command("rustup")
            .env("RUSTUP_HOME", &rustup_home)
            .env("RUSTUP_AUTO_INSTALL", "0")
            .args(["toolchain", "list"])
            .output()?;

        assert!(toolchains.status.success());
        assert!(!String::from_utf8(toolchains.stdout)?.contains("1.31.7"));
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
