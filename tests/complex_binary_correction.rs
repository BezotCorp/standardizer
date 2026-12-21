use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn complex_binary_correction() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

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

        fs::write(
            root.join("biome.json"),
            r#"{"formatter":{"indentStyle":"space","indentWidth":2},"json":{"formatter":{"expand":"always"}}}"#,
        )?;

        let mut original = String::from("[\n");
        let mut expected = String::from("[\n");

        for index in 0..4096 {
            original.push_str(&format!(
                "{{\n\"index\":{index},\"value\":\"repeated\"\n}},\n"
            ));
            expected.push_str(&format!(
                "  {{\n    \"index\": {index},\n    \"value\": \"repeated\"\n  }},\n"
            ));
        }

        original.push_str("null\n]\n");
        expected.push_str("  null\n]\n");

        assert_ne!(original, expected);
        fs::write(root.join("scenario.json"), &original)?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        let head = git(&["rev-parse", "HEAD"])?;
        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(fs::read(root.join("scenario.json"))?, expected.as_bytes());

        assert_eq!(git(&["show", ":scenario.json"])?, expected.as_bytes());

        let index = git(&["ls-files", "--stage"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(git(&["ls-files", "--stage"])?, index);

        assert_eq!(fs::read(root.join("scenario.json"))?, expected.as_bytes());

        assert_eq!(git(&["rev-parse", "HEAD"])?, head);
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(!root.join(".standardizer/prepared").exists());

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
