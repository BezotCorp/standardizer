use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn detached_rust_members() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .args([
            "untracked",
            "--workspace",
            "2024",
            "--crate",
            "app",
            "2024",
            "--crate",
            "linked",
            "2024",
            "--crate",
            "crates/parser",
            "2024",
            "--crate",
            "tools/cli",
            "2024",
        ])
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

        for (path, content) in [
            (
                "Cargo.toml",
                "# products\n[workspace]\nmembers = [\"crates/*\", \"tools/cli\", \"app\"]\n",
            ),
            (
                "app/Cargo.toml",
                "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nlinked = { path = \"../linked\" }\n",
            ),
            (
                "linked/Cargo.toml",
                "[package]\nname = \"linked\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "crates/parser/Cargo.toml",
                "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "tools/cli/Cargo.toml",
                "[package]\nname = \"cli\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"standalone":["crates/parser","tools/cli","linked"]}}"#,
        )?;

        let check = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;

        assert!(
            !check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
        );
        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml"))?,
            "# products\n[workspace]\nmembers = [\"crates/*\", \"tools/cli\", \"app\"]\n"
        );

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            fs::read_to_string(root.join("Cargo.toml"))?
                .contains("# products\n[workspace]\nmembers = [\"crates/*\", \"app\"]\n")
        );

        let workspace = fs::read_to_string(root.join("Cargo.toml"))?;

        for excluded in ["\"crates/parser\"", "\"linked\""] {
            assert!(workspace.contains(excluded), "{workspace}");
        }

        for manifest in [
            "Cargo.toml",
            "crates/parser/Cargo.toml",
            "tools/cli/Cargo.toml",
            "linked/Cargo.toml",
        ] {
            let metadata = command("cargo")
                .env("RUSTUP_TOOLCHAIN", "stable")
                .env("RUSTUP_AUTO_INSTALL", "0")
                .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
                .args(["--manifest-path", manifest])
                .output()?;

            assert!(
                metadata.status.success(),
                "{manifest}: {}",
                String::from_utf8_lossy(&metadata.stderr)
            );
        }

        let second = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;

        assert!(
            second.status.success(),
            "{}",
            String::from_utf8_lossy(&second.stderr)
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
