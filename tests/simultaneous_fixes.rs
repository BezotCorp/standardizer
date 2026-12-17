use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn simultaneous_fixes() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare integration scenario"])?;

        let head = git(&["rev-parse", "HEAD"])?;
        let tracked = git(&["ls-files", "-z"])?;
        let tracked_paths = String::from_utf8(tracked.clone())?;

        let paths: Vec<&str> = tracked_paths
            .split('\0')
            .filter(|path| !path.is_empty())
            .collect();

        let snapshot = || -> Result<_, Box<dyn Error>> {
            paths
                .iter()
                .map(|&path| fs::read(root.join(path)))
                .collect::<Result<Vec<_>, _>>()
                .map_err(Into::into)
        };

        let original = snapshot()?;
        let original_index = git(&["ls-files", "--stage"])?;

        let protected = b"fn protected(){println!(\"protected\");}\n";
        fs::write(root.join("protected.rs"), protected)?;

        let reference = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            reference.status.success(),
            "Sequential fix failed:\n{}",
            String::from_utf8_lossy(&reference.stderr),
        );

        assert_eq!(
            fs::read(root.join("example.rs"))?,
            b"fn main() {\n    println!(\"hello\");\n}\n",
        );

        assert_eq!(git(&["ls-files", "-z"])?, tracked);
        assert!(git(&["diff", "--name-only"])?.is_empty());
        assert_eq!(fs::read(root.join("protected.rs"))?, protected);

        let expected = snapshot()?;
        let expected_index = git(&["ls-files", "--stage"])?;
        let expected_status = git(&["status", "--porcelain=v1", "--untracked-files=all"])?;

        assert_ne!(original, expected);

        git(&[
            "restore",
            "--source=HEAD",
            "--staged",
            "--worktree",
            "--",
            ".",
        ])?;

        assert_eq!(snapshot()?, original);
        assert_eq!(git(&["ls-files", "--stage"])?, original_index);

        let first = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let second = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output();

        let first = first.wait_with_output()?;
        let second = second?;

        for (name, output) in [("First fix", &first), ("Second fix", &second)] {
            println!("{name}: {}", output.status);
            println!("stdout:\n{}", String::from_utf8_lossy(&output.stdout));
            println!("stderr:\n{}", String::from_utf8_lossy(&output.stderr));

            assert!(
                output.status.success(),
                "{name} failed: {}",
                String::from_utf8_lossy(&output.stderr),
            );
        }

        let actual = snapshot()?;

        for (index, path) in paths.iter().enumerate() {
            assert_eq!(
                actual[index], expected[index],
                "Unexpected content after concurrent fixes: {path}",
            );
        }

        assert_eq!(git(&["ls-files", "-z"])?, tracked);
        assert_eq!(git(&["ls-files", "--stage"])?, expected_index);

        assert_eq!(
            git(&["status", "--porcelain=v1", "--untracked-files=all"])?,
            expected_status,
        );

        assert!(git(&["diff", "--name-only"])?.is_empty());
        assert_eq!(fs::read(root.join("protected.rs"))?, protected);
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);

        git(&["fsck", "--full"])?;
        assert!(!root.join(".git/index.lock").exists());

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
