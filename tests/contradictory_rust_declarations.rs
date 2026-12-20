use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn contradictory_rust_declarations() -> Result<(), Box<dyn Error>> {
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
            "2018",
            "--crate",
            "products/engine",
            "2018",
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
            ("Cargo.toml", "[workspace]\nmembers = [\"products/*\"]\n"),
            (
                "products/engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2018\"\n",
            ),
            ("products/engine/src/lib.rs", "pub fn  engine() {}\n"),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;

        for (configuration, message) in [
            (
                r#"{"rust":{"edition":"2024","projects":{"products/absent":{}}}}"#,
                "declared project products/absent has no Cargo package",
            ),
            (
                r#"{"rust":{"standalone":["products/engine"],"workspaces":{".":{"members":["products/engine"]}}}}"#,
                "contradictory membership",
            ),
            (
                r#"{"rust":{"workspaces":{".":{"members":["products/engine","products/absent"]}}}}"#,
                "has no Cargo package",
            ),
            (
                r#"{"rust":{"workspaces":{".":{"members":["products/*","absent/*"]}}}}"#,
                "matches no Cargo package",
            ),
            (
                r#"{"rust":{"workspaces":{".":{},"products":{"members":["engine"]}}}}"#,
                "contradictory membership",
            ),
            (
                r#"{"rust":{"workspaces":{"libraries":{"edition":"2024"}}}}"#,
                "is not a directory of this repository",
            ),
            (
                r#"{"rust":{"projects":{"products/engine":{"resolver":"2"}}}}"#,
                "unknown configuration property 'rust.projects.products/engine.resolver'",
            ),
        ] {
            fs::write(root.join(".standardizer/team.json"), configuration)?;

            let index_before = git(&["ls-files", "--stage"])?;
            let status_before = git(&["status", "--porcelain=v1", "--untracked-files=all"])?;
            let exclusions_before = fs::read(root.join(".git/info/exclude"))?;

            let output = command(env!("CARGO_BIN_EXE_standardizer"))
                .arg("fix")
                .output()?;

            let stderr = String::from_utf8_lossy(&output.stderr);

            assert!(!output.status.success(), "{configuration}: {stderr}");
            assert!(stderr.contains(message), "{configuration}: {stderr}");
            assert_eq!(git(&["ls-files", "--stage"])?, index_before);
            assert_eq!(
                git(&["status", "--porcelain=v1", "--untracked-files=all"])?,
                status_before
            );
            let exclusions_after = fs::read(root.join(".git/info/exclude"))?;
            assert!(exclusions_after.starts_with(&exclusions_before));
            assert!(
                exclusions_after
                    .ends_with(b"!/.standardizer/\n/.standardizer/*\n!/.standardizer/team.json\n")
            );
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
