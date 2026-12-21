use crate::{
    cli::prompt,
    gui::StandardizerGui,
    tools::{ToolContext, ToolManager, ToolOperation},
};
use standardizer_common::tools::Tool;
use std::{
    env,
    error::Error,
    ffi::OsString,
    io::{self, IsTerminal},
};

pub(crate) fn run(mut arguments: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
    let command = arguments.next().and_then(|value| value.into_string().ok());

    match command.as_deref() {
        None | Some("ui") => {
            require_no_more(arguments)?;

            StandardizerGui::run(env::current_dir()?)
        }

        Some("status") => {
            require_no_more(arguments)?;
            show_status()
        }

        Some("install") => {
            let tool = parse_tool(&mut arguments)?;

            require_no_more(arguments)?;

            let context = ToolContext::of(&env::current_dir()?);
            let path = ToolManager::install(tool, &context)?;

            println!("{} installed at {}", tool.display_name(), path.display(),);

            Ok(())
        }

        Some("reinstall") => {
            let tool = parse_tool(&mut arguments)?;

            let context = ToolContext::of(&env::current_dir()?);

            if !confirm(tool, ToolOperation::Reinstall, &context, arguments)? {
                return Ok(());
            }

            let path = ToolManager::reinstall(tool, &context)?;

            println!("{} reinstalled at {}", tool.display_name(), path.display(),);

            Ok(())
        }

        Some("uninstall") => {
            let tool = parse_tool(&mut arguments)?;

            let context = ToolContext::of(&env::current_dir()?);

            if !confirm(tool, ToolOperation::Uninstall, &context, arguments)? {
                return Ok(());
            }

            if ToolManager::uninstall(tool, &context)? {
                println!("{} managed installation removed", tool.display_name(),);
            } else {
                println!(
                    "{} has no Standardizer-managed installation",
                    tool.display_name(),
                );
            }

            Ok(())
        }

        Some("-h" | "--help" | "help") => {
            print!("{}", help());

            Ok(())
        }

        _ => Err(usage().into()),
    }
}

fn help() -> &'static str {
    "Manage the formatting tools used by Standardizer.

Usage: standardizer tools [COMMAND]

Commands:
  ui                 Open the graphical tool manager (default)
  status             Show which tool installations are available and in use
  install <TOOL>     Install a tool
  reinstall <TOOL> [--yes]  Reinstall a tool
  uninstall <TOOL> [--yes]  Remove a tool

Every command acts on the tools of the current directory: Rustfmt is the one
of the Rust toolchain the conventions of the repository select there.
  help               Print this help

Tools:
  biome
  rustfmt

Options:
  -h, --help  Print this help
"
}

fn show_status() -> Result<(), Box<dyn Error>> {
    let context = ToolContext::of(&env::current_dir()?);

    println!("context: {}", context.description());
    println!();

    for (index, tool) in ToolManager::MANAGED_TOOLS.iter().copied().enumerate() {
        if index > 0 {
            println!();
        }

        let status = ToolManager::status(tool, &context)?;

        println!(
            "{} ({})",
            status.tool().display_name(),
            status.tool().name(),
        );

        match status.active() {
            Some(active) => {
                println!("  status: available");

                println!("  source: {}", active.source().label(),);

                println!("  path: {}", active.path().display(),);

                println!("  version: {}", active.version(),);
            }

            None => {
                println!("  status: unavailable");
            }
        }

        println!(
            "  managed: {}",
            if status.managed_installed() {
                "installed"
            } else {
                "not installed"
            },
        );

        println!("  managed path: {}", status.managed_path().display(),);
    }

    Ok(())
}

fn confirm(
    tool: Tool,
    operation: ToolOperation,
    context: &ToolContext,
    mut arguments: impl Iterator<Item = OsString>,
) -> Result<bool, Box<dyn Error>> {
    let confirmed = match arguments.next() {
        None => false,
        Some(argument) if argument == "--yes" => true,
        Some(_) => return Err(usage().into()),
    };

    require_no_more(arguments)?;

    let Some(warning) = operation.warning(tool) else {
        return Ok(true);
    };

    eprintln!("context: {}", context.description());
    eprintln!("ATTENTION : {warning}");

    if confirmed {
        return Ok(true);
    }

    if !io::stdin().is_terminal() {
        return Err("Confirmation requise : utilisez --yes".into());
    }

    Ok(prompt::confirm("Continuer ? [o/N] ")?)
}

fn parse_tool(arguments: &mut impl Iterator<Item = OsString>) -> Result<Tool, Box<dyn Error>> {
    let name = arguments
        .next()
        .and_then(|value| value.into_string().ok())
        .ok_or_else(usage)?;

    ToolManager::from_name(&name).ok_or_else(|| format!("unknown tool: {name}",).into())
}

fn require_no_more(mut arguments: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
    if arguments.next().is_some() {
        return Err(usage().into());
    }

    Ok(())
}

fn usage() -> &'static str {
    "usage: standardizer tools [ui|status|install <TOOL>|reinstall <TOOL>|uninstall <TOOL>]\n\n\
     Run 'standardizer tools --help' for more information."
}
