mod cli;
mod configuration;
mod durable_filesystem;
mod goals;
mod native_correction;
mod project_files;
mod routing;
mod running_operation;
mod rust_projects;
mod tools;
mod tools_gui;
mod transactions;
mod versioning_system;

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
