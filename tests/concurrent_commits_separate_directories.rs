use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn concurrent_commits_separate_directories() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare concurrent commits"])?;

        let initial_head = git(&["rev-parse", "HEAD"])?;

        fs::create_dir(root.join("first"))?;
        fs::create_dir(root.join("second"))?;

        fs::write(
            root.join("first/first.rs"),
            b"fn first(){println!(\"first\");}\n",
        )?;

        fs::write(
            root.join("second/second.rs"),
            b"fn second(){println!(\"second\");}\n",
        )?;

        fs::write(
            root.join("protected.rs"),
            b"fn protected(){println!(\"protected\");}\n",
        )?;

        git(&["add", "--", "first/first.rs", "second/second.rs"])?;

        let hooks = root.join(".git/test-hooks");

        fs::create_dir_all(&hooks)?;

        let hook = hooks.join("pre-commit");

        fs::write(
            &hook,
            r#"#!/bin/sh
set -eu

root=$(git rev-parse --show-toplevel)
cd "$root"

git_dir=$(git rev-parse --absolute-git-dir)
trace="$git_dir/standardizer-$STANDARDIZER_TEST_COMMIT"

printf 'started\n' > "$trace"

result=0
"$STANDARDIZER_TEST_BINARY" fix || result=$?

printf 'finished:%s\n' "$result" >> "$trace"

exit "$result"
"#,
        )?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755))?;
        }

        git(&["config", "core.hooksPath", ".git/test-hooks"])?;

        let first_directory = root.join("first");
        let second_directory = root.join("second");

        let commit = |path: &std::path::Path, name: &str| {
            let mut process = command("git");

            process
                .current_dir(path)
                .env(
                    "STANDARDIZER_TEST_BINARY",
                    env!("CARGO_BIN_EXE_standardizer"),
                )
                .env("STANDARDIZER_TEST_COMMIT", name)
                .args(["commit", "-m", name])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());

            process
        };

        let first = commit(&first_directory, "first").spawn()?;

        let second = commit(&second_directory, "second").spawn();

        let first_output = first.wait_with_output();

        let second_output = match second {
            Ok(process) => process.wait_with_output(),
            Err(error) => Err(error),
        };

        let first_output = first_output?;
        let second_output = second_output?;

        let mut hook_failures = Vec::new();

        for (name, output) in [("first", &first_output), ("second", &second_output)] {
            println!("\n=== COMMIT {name} ===");
            println!("Status: {}", output.status);

            println!("stdout:\n{}", String::from_utf8_lossy(&output.stdout));

            println!("stderr:\n{}", String::from_utf8_lossy(&output.stderr));

            let trace = root.join(".git").join(format!("standardizer-{name}"));

            if trace.exists() {
                let content = fs::read_to_string(&trace)?;

                println!("Hook trace:\n{content}");

                let stderr = String::from_utf8_lossy(&output.stderr);

                let index_locked = !output.status.success()
                    && content == "started\nfinished:1\n"
                    && stderr.contains("standardizer: command failed:")
                    && stderr.contains("fatal: Unable to create")
                    && stderr.contains("index.lock")
                    && stderr.contains("File exists");

                if index_locked {
                    println!("Git correctly refused concurrent index access");
                } else if content != "started\nfinished:0\n" {
                    hook_failures.push((name, content));
                }
            } else {
                println!("Hook was not reached");
            }
        }

        println!(
            "\n=== FINAL STATUS ===\n{}",
            String::from_utf8_lossy(&git(&[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
            ])?)
        );

        println!(
            "\n=== FINAL INDEX ===\n{}",
            String::from_utf8_lossy(&git(&["ls-files", "--stage"])?)
        );

        let initial_head = std::str::from_utf8(&initial_head)?.trim();

        let range = format!("{initial_head}..HEAD");

        println!(
            "\n=== CREATED COMMITS ===\n{}",
            String::from_utf8_lossy(&git(&["log", "--format=fuller", "--name-status", &range,])?)
        );

        git(&["fsck", "--full"])?;

        assert!(!root.join(".git/index.lock").exists());

        assert_eq!(
            fs::read(root.join("protected.rs"))?,
            b"fn protected(){println!(\"protected\");}\n"
        );

        assert!(git(&["ls-files", "--", "protected.rs"])?.is_empty());

        assert_eq!(
            git(&["status", "--porcelain=v1", "--", "protected.rs"])?,
            b"?? protected.rs\n"
        );

        for (path, original, formatted) in [
            (
                "first/first.rs",
                &b"fn first(){println!(\"first\");}\n"[..],
                &b"fn first() {\n    println!(\"first\");\n}\n"[..],
            ),
            (
                "second/second.rs",
                &b"fn second(){println!(\"second\");}\n"[..],
                &b"fn second() {\n    println!(\"second\");\n}\n"[..],
            ),
        ] {
            let content = fs::read(root.join(path))?;

            assert!(
                content == original || content == formatted,
                "Unexpected working tree content: {path}"
            );

            let index_path = format!(":{path}");
            let indexed = git(&["show", &index_path])?;

            assert!(
                indexed == original || indexed == formatted,
                "Unexpected index content: {path}"
            );
        }

        assert!(
            hook_failures.is_empty(),
            "Standardizer failed inside a pre-commit hook: {hook_failures:?}"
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
