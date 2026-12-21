use std::{env, error::Error, fs, path::PathBuf, process::Command};

use crate::simulators;

#[test]
fn concurrent_member_after_correction() -> Result<(), Box<dyn Error>> {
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

        let path = env::var_os("PATH").ok_or("Missing PATH")?;

        let git_binary = env::split_paths(&path)
            .map(|directory| directory.join(format!("git{}", env::consts::EXE_SUFFIX)))
            .find(|candidate| candidate.is_file())
            .ok_or("Git executable not found")?;

        let wrappers = root.join(".git/wrappers");
        fs::create_dir(&wrappers)?;

        simulators::compile(
            include_str!("simulators/git_interceptor.rs"),
            &root.join(".git/simulations"),
            &wrappers.join(format!("git{}", env::consts::EXE_SUFFIX)),
        )?;

        let mut directories = vec![wrappers];
        directories.extend(env::split_paths(&path));

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", env::join_paths(directories)?)
            .env("SIMULATED_GIT_REAL", &git_binary)
            .env("SIMULATED_GIT_TRIGGER", "hash-object")
            .env(
                "SIMULATED_GIT_CONDITION",
                ".standardizer/transactions/updating_versioning",
            )
            .env("SIMULATED_GIT_MARKER", ".git/intervened")
            .env("SIMULATED_GIT_EFFECT", "append")
            .env("SIMULATED_GIT_TARGET", "crates/parser/Cargo.toml")
            .env("SIMULATED_GIT_CONTENT", "# developer\n")
            .arg("fix")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(root.join(".git/intervened").is_dir());
        assert!(output.status.success(), "{stderr}");
        assert!(fs::read_to_string(root.join("Cargo.toml"))?.contains("[workspace.package]"));
        assert!(
            fs::read_to_string(root.join("crates/engine/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert!(
            fs::read_to_string(root.join("crates/parser/Cargo.toml"))?
                .contains("edition.workspace = true")
        );
        assert!(fs::read_to_string(root.join("crates/parser/Cargo.toml"))?.contains("# developer"));
        for path in [
            "Cargo.toml",
            "crates/engine/Cargo.toml",
            "crates/parser/Cargo.toml",
        ] {
            assert_eq!(
                String::from_utf8(git(&["show", &format!(":{path}")])?)?,
                fs::read_to_string(root.join(path))?,
                "Administered manifest {path} must be fully staged"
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
