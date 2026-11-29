pub(crate) const HELP: &str = concat!(
    "standardizer ",
    env!("CARGO_PKG_VERSION"),
    "\n",
    env!("CARGO_PKG_DESCRIPTION"),
    "

Usage: standardizer <COMMAND>

Commands:
  check      Report non-conforming files without modifying them
  fix        Apply supported corrections and stage the files that changed
  tools      Manage formatting tools (run 'standardizer tools --help')
  help       Print this help

Options:
  -h, --help     Print this help
  -V, --version  Print version
"
);

pub(crate) fn conformance_help(name: &str) -> String {
    let description = if name == "check" {
        "Report files tracked by Git that do not conform, without modifying them.\n\
         Exits with a non-zero status when a file does not conform."
    } else {
        "Apply supported corrections to files tracked by Git and stage only\n\
         the files that were changed."
    };

    format!(
        "{description}\n\n\
         Usage: standardizer {name}\n\n\
         Rust files are formatted with rustfmt; JavaScript, TypeScript, JSON,\n\
         CSS and GraphQL files are formatted with Biome.\n\n\
         Options:\n  -h, --help  Print this help\n"
    )
}
