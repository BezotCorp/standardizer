use crate::{tools::ToolManager, tools_gui::ToolsGui};
use standardizer_common::tools::Tool;
use std::{
    env,
    error::Error,
    ffi::OsString,
    io::{self, IsTerminal, Write},
};

pub(crate) struct ToolCommand;

impl ToolCommand {
    pub(crate) fn run(mut arguments: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
        let command = arguments.next().and_then(|value| value.into_string().ok());

        match command.as_deref() {
            None | Some("ui") => {
                Self::require_no_more(arguments)?;

                ToolsGui::run(env::current_dir().ok())
            }

            Some("status") => {
                Self::require_no_more(arguments)?;
                Self::status()
            }

            Some("install") => {
                let tool = Self::tool(&mut arguments)?;

                Self::require_no_more(arguments)?;

                let path = ToolManager::install(tool)?;

                println!("{} installed at {}", tool.display_name(), path.display(),);

                Ok(())
            }

            Some("reinstall") => {
                let tool = Self::tool(&mut arguments)?;

                if !Self::confirm_removal(tool, true, arguments)? {
                    return Ok(());
                }

                let path = ToolManager::reinstall(tool)?;

                println!("{} reinstalled at {}", tool.display_name(), path.display(),);

                Ok(())
            }

            Some("uninstall") => {
                let tool = Self::tool(&mut arguments)?;

                if !Self::confirm_removal(tool, false, arguments)? {
                    return Ok(());
                }

                if ToolManager::uninstall(tool)? {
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
                print!("{}", Self::help());

                Ok(())
            }

            _ => Err(Self::usage().into()),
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
  help               Print this help

Tools:
  biome
  rustfmt

Options:
  -h, --help  Print this help
"
    }

    fn status() -> Result<(), Box<dyn Error>> {
        let root = env::current_dir().ok();

        for (index, tool) in ToolManager::MANAGED_TOOLS.iter().copied().enumerate() {
            if index > 0 {
                println!();
            }

            let status = ToolManager::status(tool, root.as_deref())?;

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

    fn confirm_removal(
        tool: Tool,
        reinstall: bool,
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<bool, Box<dyn Error>> {
        let confirmed = match arguments.next() {
            None => false,
            Some(argument) if argument == "--yes" => true,
            Some(_) => return Err(Self::usage().into()),
        };

        Self::require_no_more(arguments)?;

        let warning = match (tool, reinstall) {
            (Tool::Biome, true) => {
                "La copie de Biome gérée par Standardizer sera remplacée. En cas d’échec, cette installation pourrait devenir indisponible."
            }
            (Tool::Biome, false) => {
                "La copie de Biome gérée par Standardizer sera supprimée. Les installations externes ne seront pas modifiées."
            }
            (Tool::Rustfmt, true) => {
                "Rustfmt sera désinstallé avant d’être réinstallé. En cas d’échec, Rustfmt pourrait rester indisponible pour tous les projets et applications utilisant la chaîne Rust active."
            }
            (Tool::Rustfmt, false) => {
                "Cette désinstallation affectera tous les projets et applications utilisant la chaîne Rust active. Cette opération ne concerne pas uniquement Standardizer."
            }
        };

        eprintln!("ATTENTION : {warning}");

        if confirmed {
            return Ok(true);
        }

        if !io::stdin().is_terminal() {
            return Err("Confirmation requise : utilisez --yes".into());
        }

        print!("Continuer ? [o/N] ");
        io::stdout().flush()?;

        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;

        Ok(matches!(
            answer.trim().to_ascii_lowercase().as_str(),
            "y" | "yes" | "o" | "oui",
        ))
    }

    fn tool(arguments: &mut impl Iterator<Item = OsString>) -> Result<Tool, Box<dyn Error>> {
        let name = arguments
            .next()
            .and_then(|value| value.into_string().ok())
            .ok_or_else(Self::usage)?;

        ToolManager::from_name(&name).ok_or_else(|| format!("unknown tool: {name}",).into())
    }

    fn require_no_more(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<(), Box<dyn Error>> {
        if arguments.next().is_some() {
            return Err(Self::usage().into());
        }

        Ok(())
    }

    fn usage() -> &'static str {
        "usage: standardizer tools [ui|status|install <TOOL>|reinstall <TOOL>|uninstall <TOOL>]\n\n\
         Run 'standardizer tools --help' for more information."
    }
}
