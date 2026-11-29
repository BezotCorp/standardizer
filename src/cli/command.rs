use crate::cli::help::{HELP, conformance_help};
use crate::goals::ConformancePipeline;
use crate::tools::ToolCommand;
use std::{env, error::Error, iter};

pub(crate) fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args_os().skip(1);
    let Some(command) = arguments.next() else {
        eprint!("{HELP}");

        return Err("missing command".into());
    };

    match command.to_str() {
        Some("-V" | "--version") => {
            println!("standardizer {}", env!("CARGO_PKG_VERSION"));

            Ok(())
        }

        Some("-h" | "--help" | "help") => {
            print!("{HELP}");

            Ok(())
        }

        Some("tools") => ToolCommand::run(arguments),
        Some(name @ ("check" | "fix")) => {
            let rest: Vec<_> = arguments.collect();

            if rest
                .iter()
                .any(|argument| matches!(argument.to_str(), Some("-h" | "--help")))
            {
                print!("{}", conformance_help(name));

                return Ok(());
            }

            ConformancePipeline::run(iter::once(command.clone()).chain(rest))
        }

        _ => Err(format!(
            "unknown command '{}'\n\nRun 'standardizer --help' for usage.",
            command.to_string_lossy(),
        )
        .into()),
    }
}
