use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn deduced_rust_conventions() -> Result<(), Box<dyn Error>> {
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
            "engine",
            "2018",
            "--crate",
            "parser",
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
        fs::remove_file(root.join("example.rs"))?;

        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers = [\"engine\", \"parser\"]\ndefault-members = [\"engine\", \"parser\"]\n",
        )?;

        // The manifests are tracked; the real Cargo targets are not
        // formatting candidates for this version-deduction scenario.
        git(&["add", "--all"])?;
        git(&[
            "rm",
            "--cached",
            "--",
            "engine/src/lib.rs",
            "parser/src/lib.rs",
        ])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;
        assert!(root.join("engine/src/lib.rs").is_file());
        assert!(root.join("parser/src/lib.rs").is_file());
        assert!(git(&["ls-files", "--", "engine/src/lib.rs", "parser/src/lib.rs"])?.is_empty());

        let read = |path: &str| fs::read_to_string(root.join(path));
        let fix = |configuration: &str| -> Result<String, Box<dyn Error>> {
            fs::write(root.join(".standardizer/team.json"), configuration)?;

            let output = command(env!("CARGO_BIN_EXE_standardizer"))
                .arg("fix")
                .output()?;
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

            assert!(output.status.success(), "{configuration}: {stderr}");

            Ok(stderr)
        };

        fs::create_dir_all(root.join(".standardizer"))?;

        // A channel moves: it selects the toolchain and deduces nothing.
        fix(r#"{"rust":{"version":"stable"}}"#)?;

        assert_eq!(
            read("rust-toolchain.toml")?,
            "[toolchain]\nchannel = \"stable\"\n"
        );
        assert!(!read("engine/Cargo.toml")?.contains("rust-version"));
        assert!(read("engine/Cargo.toml")?.contains("edition = \"2018\""));
        assert!(!read("Cargo.toml")?.contains("resolver"));

        // Rust 1.80 supports edition 2021 and resolver 2, never resolver 3,
        // even for a virtual workspace, and reads inherited values.
        let stderr = fix(r#"{"rust":{"version":"1.80"}}"#)?;

        assert!(stderr.contains("deduced"), "{stderr}");
        assert_eq!(
            read("rust-toolchain.toml")?,
            "[toolchain]\nchannel = \"1.80\"\n"
        );

        let workspace = read("Cargo.toml")?;

        assert!(workspace.contains("resolver = \"2\""), "{workspace}");
        assert!(workspace.contains("edition = \"2021\""), "{workspace}");
        assert!(workspace.contains("rust-version = \"1.80\""), "{workspace}");

        for name in ["engine", "parser"] {
            let manifest = read(&format!("{name}/Cargo.toml"))?;

            assert!(manifest.contains("edition.workspace = true"), "{manifest}");
            assert!(
                manifest.contains("rust-version.workspace = true"),
                "{manifest}"
            );
        }

        // A minimum older than 1.64 keeps literal values, which its Cargo
        // reads, and an explicit edition stays an exception to the deduction.
        fix(
            r#"{"rust":{"version":"1.80","min_version":"1.60","projects":{"parser":{"edition":"2018"}}}}"#,
        )?;

        let engine = read("engine/Cargo.toml")?;
        let parser = read("parser/Cargo.toml")?;

        assert!(engine.contains("edition = \"2021\""), "{engine}");
        assert!(engine.contains("rust-version = \"1.60\""), "{engine}");
        assert!(!engine.contains(".workspace"), "{engine}");
        assert!(parser.contains("edition = \"2018\""), "{parser}");
        assert!(parser.contains("rust-version = \"1.60\""), "{parser}");
        assert!(!parser.contains(".workspace"), "{parser}");

        // Declared members drop a removed package from default-members too,
        // so that Cargo still accepts the workspace.
        fix(r#"{"rust":{"version":"1.80","workspaces":{".":{"members":["engine"]}}}}"#)?;

        let workspace = read("Cargo.toml")?;

        assert!(workspace.contains("members = [\"engine\"]"), "{workspace}");
        assert!(
            workspace.contains("default-members = [\"engine\"]"),
            "{workspace}"
        );

        let metadata = command("cargo")
            .env("RUSTUP_TOOLCHAIN", "stable")
            .env("RUSTUP_AUTO_INSTALL", "0")
            .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
            .args(["--manifest-path", "Cargo.toml"])
            .output()?;

        assert!(
            metadata.status.success(),
            "{}",
            String::from_utf8_lossy(&metadata.stderr)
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
