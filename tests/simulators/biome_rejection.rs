// A Biome executable that projects `scenario.json` onto a fixed content, and
// rejects the validation of that projection until
// `.git/scenario-validation-allowed` exists. A rejection of a projection is
// recorded in `.git/scenario-validation-rejected`.
//
// Every path is relative to the working directory of the invocation.

use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();

    if arguments.first().is_some_and(|first| first == "--version") {
        println!("Version: 999.0.0");

        return ExitCode::SUCCESS;
    }

    for argument in &arguments {
        if argument == "--stdin-file-path=scenario.json" {
            fs::write(".git/scenario-projected", []).expect("Cannot record the projection");

            io::copy(&mut io::stdin(), &mut io::sink()).expect("Cannot read the input");

            io::stdout()
                .write_all(b"{\"value\": 1}\n")
                .expect("Cannot write the projection");

            return ExitCode::SUCCESS;
        }

        if argument.starts_with("--stdin-file-path=") {
            io::copy(&mut io::stdin(), &mut io::stdout()).expect("Cannot copy the input");

            return ExitCode::SUCCESS;
        }
    }

    for argument in &arguments {
        if argument == "scenario.json" {
            let projected = Path::new(".git/scenario-projected").is_file();

            if projected && Path::new(".git/scenario-validation-allowed").is_file() {
                return ExitCode::SUCCESS;
            }

            if projected {
                fs::write(".git/scenario-validation-rejected", [])
                    .expect("Cannot record the rejection");
            }

            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
