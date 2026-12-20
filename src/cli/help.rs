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
  resume     Complete a correction interrupted before its end
  tools      Manage formatting tools (run 'standardizer tools --help')
  help       Print this help

Options:
  -h, --help     Print this help
  -V, --version  Print version
"
);

pub(crate) const RESUME_HELP: &str = "\
Complete a correction interrupted before its end. Files the interruption left
to evaluate again are corrected; nothing else is. Succeeds when no correction
was interrupted. `fix` recovers the same way first, then corrects everything.

Usage: standardizer resume

Options:
  -h, --help  Print this help
";

pub(crate) fn conformance_help(name: &str) -> String {
    let description = if name == "check" {
        "Report files that do not conform, without modifying anything: sources\n\
         tracked by Git and the native configuration of declared conventions.\n\
         Exits with a non-zero status when a file does not conform."
    } else {
        "Apply declared conventions to native configuration files and format\n\
         sources tracked by Git. A file governed by the team configuration is\n\
         staged as a whole; any other file is staged only if it matched the\n\
         Git index beforehand. Do not modify the repository while it runs."
    };

    format!(
        "{description}\n\n\
         Usage: standardizer {name}\n\n\
         Rust files are formatted with rustfmt; JavaScript, TypeScript, JSON,\n\
         CSS and GraphQL files are formatted with Biome.\n\n\
         Options:\n  -h, --help  Print this help\n"
    )
}
