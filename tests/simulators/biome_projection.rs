// A Biome executable that projects `scenario.json` onto the content of
// `.git/scenario-expected`, records that the projection happened, and only
// validates `scenario.json` once it holds that content.
//
// Every path is relative to the working directory of the invocation.

use std::{
    env, fs,
    io::{self, Write},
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

            let expected = fs::read(".git/scenario-expected").expect("Cannot read the projection");

            io::stdout()
                .write_all(&expected)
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
            let current = fs::read("scenario.json");
            let expected = fs::read(".git/scenario-expected");

            match (current, expected) {
                (Ok(current), Ok(expected)) if current == expected => {}
                _ => return ExitCode::FAILURE,
            }
        }
    }

    ExitCode::SUCCESS
}
