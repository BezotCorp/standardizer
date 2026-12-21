use std::io::{self, IsTerminal, Write};

/// Whether a person can answer a question on the terminal.
pub(crate) fn is_interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// Asks `question` on the terminal and tells whether the answer is yes.
pub(crate) fn confirm(question: &str) -> io::Result<bool> {
    print!("{question}");
    io::stdout().flush()?;

    let mut answer = String::new();

    io::stdin().read_line(&mut answer)?;

    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes" | "o" | "oui",
    ))
}
