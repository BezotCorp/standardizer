use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn automatic_deletion_policies() -> Result<(), Box<dyn Error>> {
    let policies = [
        (None, None, false, true),
        (Some("never"), None, false, false),
        (Some("only_deletions_remaining"), None, false, true),
        (Some("always"), None, true, true),
        (None, Some("never"), false, false),
        (None, Some("always"), true, true),
        (Some("never"), Some("always"), false, false),
        (Some("always"), Some("never"), true, true),
    ];

    for scenario in [
        "deletion-unstaged",
        "deletion-with-modification",
        "deletion-with-untracked",
    ] {
        for (team, developer, mixed, isolated) in policies {
            let expected = if scenario == "deletion-unstaged" {
                isolated
            } else {
                mixed
            };

            let mut preparation = Command::new("standardizer-prepare-test-repository");

            for (key, _) in env::vars_os() {
                if key.to_string_lossy().starts_with("GIT_") {
                    preparation.env_remove(key);
                }
            }

            let preparation = preparation.arg(scenario).output()?;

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

                let git = |arguments: &[&str]| -> Result<Vec<u8>, Box<dyn Error>> {
                    let output = command("git").args(arguments).output()?;

                    assert!(
                        output.status.success(),
                        "{}",
                        String::from_utf8_lossy(&output.stderr)
                    );

                    Ok(output.stdout)
                };

                if team.is_some() || developer.is_some() {
                    fs::create_dir_all(root.join(".standardizer"))?;
                }

                for (name, policy) in [("team.json", team), ("dev.json", developer)] {
                    if let Some(policy) = policy {
                        fs::write(
                            root.join(".standardizer").join(name),
                            format!(
                                "{{\"versioning\":{{\"automatic_deletions\":\"{policy}\"}}}}\n"
                            ),
                        )?;
                    }
                }

                if team.is_some() {
                    git(&["add", "--", ".standardizer/team.json"])?;
                }

                let deleted = root.join("example.rs");
                let preserved = root.join("other.rs");
                let untracked = root.join("untracked.rs");

                assert!(!deleted.exists());

                let deleted_before = git(&["ls-files", "--stage", "--", "example.rs"])?;

                assert!(!deleted_before.is_empty());

                let preserved_before = fs::read(&preserved)?;
                let preserved_index_before = git(&["ls-files", "--stage", "--", "other.rs"])?;

                assert!(!preserved_index_before.is_empty());

                let untracked_before = if untracked.exists() {
                    Some(fs::read(&untracked)?)
                } else {
                    None
                };

                let untracked_index_before = git(&["ls-files", "--stage", "--", "untracked.rs"])?;

                assert!(untracked_index_before.is_empty());

                let head_before = git(&["rev-parse", "HEAD"])?;

                let status_before = git(&[
                    "status",
                    "--porcelain=v1",
                    "--untracked-files=all",
                    "--",
                    "example.rs",
                    "other.rs",
                    "untracked.rs",
                ])?;

                let expected_before = match scenario {
                    "deletion-unstaged" => " D example.rs\n",
                    "deletion-with-modification" => " D example.rs\n M other.rs\n",
                    "deletion-with-untracked" => " D example.rs\n?? untracked.rs\n",
                    _ => unreachable!(),
                };

                assert_eq!(String::from_utf8(status_before)?, expected_before);

                let output = command(env!("CARGO_BIN_EXE_standardizer"))
                    .arg("fix")
                    .output()?;

                assert!(
                    output.status.success(),
                    "{scenario}, team={team:?}, developer={developer:?}\n{}\n{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );

                assert!(!deleted.exists());

                let deleted_after = git(&["ls-files", "--stage", "--", "example.rs"])?;

                if expected {
                    assert!(deleted_after.is_empty());
                } else {
                    assert_eq!(deleted_after, deleted_before);
                }

                assert_eq!(fs::read(&preserved)?, preserved_before);

                assert_eq!(
                    git(&["ls-files", "--stage", "--", "other.rs"])?,
                    preserved_index_before
                );

                if let Some(content) = untracked_before {
                    assert_eq!(fs::read(&untracked)?, content);
                } else {
                    assert!(!untracked.exists());
                }

                assert_eq!(
                    git(&["ls-files", "--stage", "--", "untracked.rs"])?,
                    untracked_index_before
                );

                assert_eq!(git(&["rev-parse", "HEAD"])?, head_before);

                let expected_after = if expected {
                    expected_before.replacen(" D example.rs", "D  example.rs", 1)
                } else {
                    expected_before.to_owned()
                };

                assert_eq!(
                    String::from_utf8(git(&[
                        "status",
                        "--porcelain=v1",
                        "--untracked-files=all",
                        "--",
                        "example.rs",
                        "other.rs",
                        "untracked.rs",
                    ])?)?,
                    expected_after,
                    "{scenario}, team={team:?}, developer={developer:?}"
                );

                Ok(())
            });

            let cleanup = fs::remove_dir_all(&root);

            match result {
                Ok(result) => {
                    cleanup?;
                    result?;
                }
                Err(payload) => {
                    if let Err(error) = cleanup {
                        eprintln!("Repository cleanup failed: {error}");
                    }

                    std::panic::resume_unwind(payload);
                }
            }
        }
    }

    Ok(())
}
