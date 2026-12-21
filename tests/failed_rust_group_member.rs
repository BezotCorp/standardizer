use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn failed_rust_group_member() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    let preparation = preparation
        .args([
            "untracked",
            "--workspace",
            "2021",
            "--crate",
            "crates/engine",
            "2021",
            "--crate",
            "crates/parser",
            "2021",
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
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
            (
                "crates/engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "crates/parser/Cargo.toml",
                "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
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
            r#"{"rust":{"edition":"2024"}}"#,
        )?;

        // Read-only is the permission both Unix modes and Windows attributes
        // can express, and the one Standardizer checks before publishing.
        let manifest = root.join("crates/parser/Cargo.toml");
        let original_permissions = fs::metadata(&manifest)?.permissions();
        let mut permissions = original_permissions.clone();
        let head = git(&["rev-parse", "HEAD"])?;
        let original_parser = fs::read(&manifest)?;
        let original_parser_index = git(&["show", ":crates/parser/Cargo.toml"])?;

        permissions.set_readonly(true);
        fs::set_permissions(&manifest, permissions)?;
        assert!(fs::metadata(&manifest)?.permissions().readonly());

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output();

        // Restore the permissions even when running the command fails.
        fs::set_permissions(&manifest, original_permissions)?;

        let output = output?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{stderr}");
        assert!(stderr.contains("it is read-only"), "{stderr}");
        assert!(fs::read_to_string(root.join("Cargo.toml"))?.contains("[workspace.package]"));
        assert!(
            fs::read_to_string(root.join("crates/engine/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert_eq!(
            fs::read_to_string(root.join("crates/parser/Cargo.toml"))?,
            "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
        );
        for path in ["Cargo.toml", "crates/engine/Cargo.toml"] {
            assert_eq!(
                String::from_utf8(git(&["show", &format!(":{path}")])?)?,
                fs::read_to_string(root.join(path))?
            );
        }
        assert!(
            String::from_utf8(git(&["show", ":crates/parser/Cargo.toml"])?)?
                .contains("edition = \"2021\"")
        );

        assert_eq!(fs::read_dir(root.join("crates/parser"))?.count(), 2);
        assert_eq!(
            git(&["show", ":crates/parser/Cargo.toml"])?,
            original_parser_index
        );
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);

        let transactions = root.join(".standardizer/transactions");
        let prepared = root.join(".standardizer/prepared");

        assert!(transactions.join("applying_changes").is_file());
        assert!(!transactions.join("changes_applied").exists());

        let digest = |content: &[u8]| -> String {
            Sha256::digest(content)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        };

        // Inspect the transaction produced by the failed fix, not a fixture
        // manufactured for recovery.
        let mut expected = None;

        for entry in fs::read_dir(&prepared)? {
            let entry = entry?.path();

            if fs::read_to_string(entry.join("path"))?.replace('\\', "/")
                == "crates/parser/Cargo.toml"
            {
                assert_eq!(
                    fs::read_to_string(entry.join("before.sha256"))?,
                    digest(&original_parser)
                );
                expected = Some(fs::read_to_string(entry.join("after.sha256"))?);
            }
        }

        let expected = expected.ok_or("missing persisted parser correction")?;
        assert_ne!(expected, digest(&original_parser));

        let workspace = fs::read(root.join("Cargo.toml"))?;
        let engine = fs::read(root.join("crates/engine/Cargo.toml"))?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");
        assert!(stderr.contains("recovery completed"), "{stderr}");
        assert!(
            !stderr.contains("evaluating recovered files again"),
            "{stderr}"
        );

        let parser = fs::read(&manifest)?;

        assert_eq!(digest(&parser), expected);
        assert!(std::str::from_utf8(&parser)?.contains("edition.workspace = true"));
        assert_eq!(git(&["show", ":crates/parser/Cargo.toml"])?, parser);
        assert_eq!(fs::read(root.join("Cargo.toml"))?, workspace);
        assert_eq!(git(&["show", ":Cargo.toml"])?, workspace);
        assert_eq!(fs::read(root.join("crates/engine/Cargo.toml"))?, engine);
        assert_eq!(git(&["show", ":crates/engine/Cargo.toml"])?, engine);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert!(!transactions.exists());
        assert!(!prepared.exists());

        let index = git(&["ls-files", "--stage"])?;
        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("resume")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert_eq!(fs::read(&manifest)?, parser);
        assert!(!transactions.exists());
        assert!(!prepared.exists());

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
