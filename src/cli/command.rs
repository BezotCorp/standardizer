use crate::cli::help::{HELP, RESUME_HELP, conformance_help};
use crate::goals::{ConformancePipeline, Recovery};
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
        Some("resume") => {
            let rest: Vec<_> = arguments.collect();

            match rest.first().and_then(|argument| argument.to_str()) {
                None if rest.is_empty() => Recovery::run(),
                Some("-h" | "--help") if rest.len() == 1 => {
                    print!("{RESUME_HELP}");

                    Ok(())
                }
                _ => Err("'resume' takes no argument".into()),
            }
        }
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
