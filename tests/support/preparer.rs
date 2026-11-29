use std::{env, error::Error, path::PathBuf, process::Command};

pub(crate) struct Preparer;

impl Preparer {
    pub(crate) fn prepare(scenario: &str) -> Result<PathBuf, Box<dyn Error>> {
        let output = Command::new("standardizer-prepare-test-repository")
            .arg(scenario)
            .output()?;

        if !output.status.success() {
            return Err(format!(
                "Repository preparation failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }

        let stdout = String::from_utf8(output.stdout)?;
        let root = PathBuf::from(stdout.trim()).canonicalize()?;
        let temporary = env::temp_dir().canonicalize()?;

        if root.parent() != Some(temporary.as_path()) {
            return Err(format!("Repository outside temporary root: {}", root.display()).into());
        }

        if !root
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("standardizer-test-"))
        {
            return Err(format!("Unexpected temporary repository: {}", root.display()).into());
        }

        if !root.join(".git").is_dir() {
            return Err(format!("Invalid prepared Git repository: {}", root.display()).into());
        }

        Ok(root)
    }
}
