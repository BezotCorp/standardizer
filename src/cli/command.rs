use crate::cli::{
    help::{HELP, RESUME_HELP, conformance_help},
    tools_command,
};
use crate::goals::ConformancePipeline;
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

        Some("tools") => tools_command::run(arguments),
        Some(name @ ("check" | "fix" | "resume")) => {
            let rest: Vec<_> = arguments.collect();

            if rest
                .iter()
                .any(|argument| matches!(argument.to_str(), Some("-h" | "--help")))
            {
                if name == "resume" {
                    print!("{RESUME_HELP}");
                } else {
                    print!("{}", conformance_help(name));
                }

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
