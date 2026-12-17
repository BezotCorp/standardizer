mod cargo_metadata;
mod cli;
mod configuration;
mod git_repository;
mod goals;
mod project_file;
mod resolved_tool;
mod routing;
mod runnung_operation;
mod tools;
mod tools_gui;

use std::process::ExitCode;

fn main() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("standardizer: {error}");
            ExitCode::FAILURE
        }
    }
}
