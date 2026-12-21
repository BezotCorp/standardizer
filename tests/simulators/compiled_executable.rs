use std::{env, error::Error, fs, path::Path, process::Command};

/// Compiles the source of an executable simulation and installs the result as
/// `executable`. The compilation happens in `scratch` so that no compiler
/// artifact ends up next to the installed executable.
pub fn compile(source: &str, scratch: &Path, executable: &Path) -> Result<(), Box<dyn Error>> {
    let name = executable
        .file_stem()
        .ok_or("Missing executable name")?
        .to_string_lossy()
        .into_owned();

    fs::create_dir_all(scratch)?;

    let source_path = scratch.join(format!("{name}.rs"));
    let built = scratch.join(format!("{name}{}", env::consts::EXE_SUFFIX));

    fs::write(&source_path, source)?;

    let compilation = Command::new("rustc")
        .args(["--edition", "2024"])
        .arg(&source_path)
        .arg("-o")
        .arg(&built)
        .output()?;

    assert!(
        compilation.status.success(),
        "{}",
        String::from_utf8_lossy(&compilation.stderr)
    );

    fs::copy(&built, executable)?;

    Ok(())
}
