use crate::support::TestRepository;
use std::error::Error;

#[test]
fn nested_paths_with_spaces_and_unicode_are_formatted() -> Result<(), Box<dyn Error>> {
    let repository = TestRepository::from_scenario("untracked")?;
    repository.git(&["clean", "-fd"])?;

    let rust = "nested directory/répertoire/example.rs";
    let typescript = "nested directory/répertoire/example.ts";
    let rust_source = "fn example(){println!(\"hello\");}\n";
    let typescript_source = "const message:string='hello';\n";

    repository.tracked(rust, rust_source)?;
    repository.tracked(typescript, typescript_source)?;

    repository.run_real("fix")?;

    for (path, before) in [(rust, rust_source), (typescript, typescript_source)] {
        let after = repository.read(path)?;

        assert_ne!(after, before);
        assert_eq!(repository.index(path)?, after);
    }

    repository.run_real("check")?;

    Ok(())
}

#[test]
fn partially_staged_nested_file_is_preserved() -> Result<(), Box<dyn Error>> {
    let repository = TestRepository::from_scenario("untracked")?;
    repository.git(&["clean", "-fd"])?;

    let path = "nested directory/répertoire/example.rs";

    repository.tracked(path, "fn example() {}\n")?;
    repository.write(path, "fn example(){println!(\"staged\");}\n")?;
    repository.git(&["add", "--", path])?;
    repository.write(path, "fn example(){println!(\"working\");}\n")?;

    let index = repository.index(path)?;
    let source = repository.read(path)?;
    let status = repository.status()?;

    repository.run_real("fix")?;

    assert_eq!(repository.index(path)?, index);
    assert_eq!(repository.read(path)?, source);
    assert_eq!(repository.status()?, status);

    Ok(())
}

#[test]
fn real_formatting_is_idempotent() -> Result<(), Box<dyn Error>> {
    let repository = TestRepository::from_scenario("tracked")?;

    repository.run_real("fix")?;

    let index = repository.git(&["ls-files", "--stage", "-z"])?;
    let status = repository.status()?;
    let rust = repository.read("example.rs")?;
    let typescript = repository.read("example.ts")?;

    repository.run_real("fix")?;
    repository.run_real("check")?;

    assert_eq!(repository.git(&["ls-files", "--stage", "-z"])?, index);
    assert_eq!(repository.status()?, status);
    assert_eq!(repository.read("example.rs")?, rust);
    assert_eq!(repository.read("example.ts")?, typescript);

    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_native_path_separators_are_supported() -> Result<(), Box<dyn Error>> {
    let repository = TestRepository::from_scenario("untracked")?;
    repository.git(&["clean", "-fd"])?;

    let native_path = r"nested directory\example.rs";
    let git_path = "nested directory/example.rs";
    let before = "fn example(){println!(\"hello\");}\n";

    repository.write(native_path, before)?;
    repository.git(&["add", "--", git_path])?;

    repository.run_real("fix")?;

    let after = repository.read(native_path)?;

    assert_ne!(after, before);
    assert_eq!(repository.read(git_path)?, after);
    assert_eq!(repository.index(git_path)?, after);

    repository.run_real("check")?;

    Ok(())
}
