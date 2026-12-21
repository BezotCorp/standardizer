// A Git executable that forwards every invocation to the real Git, and
// intervenes once when the configured invocation happens.
//
// SIMULATED_GIT_REAL       the real Git executable
// SIMULATED_GIT_TRIGGER    the Git subcommand that triggers the intervention
// SIMULATED_GIT_CONDITION  a path that must exist for the intervention to happen
// SIMULATED_GIT_MARKER     a directory created atomically so the intervention
//                          happens once, and so the test can prove it happened
// SIMULATED_GIT_EFFECT     append | create | replace-directory | pause | hold
// SIMULATED_GIT_TARGET     the path the effect applies to
// SIMULATED_GIT_CONTENT    the text to append or write, or the destination
//                          directory of replace-directory
// SIMULATED_GIT_LINK       the symbolic link target of replace-directory
// SIMULATED_GIT_RELEASE    the path whose existence ends a pause or a hold
//
// Every path is relative to the working directory of the invocation.

use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    thread,
    time::{Duration, Instant},
};

fn variable(name: &str) -> Option<String> {
    env::var(name).ok()
}

fn required(name: &str) -> String {
    variable(name).unwrap_or_else(|| panic!("Missing {name}"))
}

fn wait_for_release() {
    let release = PathBuf::from(required("SIMULATED_GIT_RELEASE"));
    let deadline = Instant::now() + Duration::from_secs(60);

    while !release.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
}

fn replace_directory(directory: &Path, destination: &Path, link: &str) {
    fs::rename(directory, destination).expect("Cannot move the directory");

    let link: PathBuf = link.split('/').collect();

    #[cfg(unix)]
    std::os::unix::fs::symlink(&link, directory).expect("Cannot create the symbolic link");

    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(&link, directory).expect("Cannot create the symbolic link");
}

fn triggered(arguments: &[std::ffi::OsString]) -> bool {
    let Some(trigger) = variable("SIMULATED_GIT_TRIGGER") else {
        return false;
    };

    if arguments.first().is_none_or(|first| *first != *trigger) {
        return false;
    }

    if variable("SIMULATED_GIT_CONDITION").is_some_and(|condition| !Path::new(&condition).exists())
    {
        return false;
    }

    variable("SIMULATED_GIT_MARKER").is_none_or(|marker| fs::create_dir(marker).is_ok())
}

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();

    if triggered(&arguments) {
        let target = || PathBuf::from(required("SIMULATED_GIT_TARGET"));

        match required("SIMULATED_GIT_EFFECT").as_str() {
            "append" => {
                let mut file = OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(target())
                    .expect("Cannot open the target");

                file.write_all(required("SIMULATED_GIT_CONTENT").as_bytes())
                    .expect("Cannot append to the target");
            }
            "create" => {
                fs::write(target(), required("SIMULATED_GIT_CONTENT"))
                    .expect("Cannot write the target");
            }
            "replace-directory" => {
                replace_directory(
                    &target(),
                    Path::new(&required("SIMULATED_GIT_CONTENT")),
                    &required("SIMULATED_GIT_LINK"),
                );
            }
            "pause" => {
                fs::write(target(), []).expect("Cannot write the target");
                wait_for_release();
            }
            "hold" => {
                wait_for_release();

                return ExitCode::FAILURE;
            }
            effect => panic!("Unknown effect {effect}"),
        }
    }

    let status = Command::new(required("SIMULATED_GIT_REAL"))
        .args(&arguments)
        .status()
        .expect("Cannot run the real Git");

    match status.code() {
        Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        None => ExitCode::FAILURE,
    }
}
