use std::{
    error::Error,
    io::Write,
    process::{Command, Output, Stdio},
    thread,
};

/// Runs a formatter on a content given on its standard input.
pub(crate) struct FormatterProcess;

impl FormatterProcess {
    pub(crate) fn pipe(command: &mut Command, content: &[u8]) -> Result<Output, Box<dyn Error>> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut input = child
            .stdin
            .take()
            .ok_or("missing formatter standard input")?;

        // Written from another thread: the formatter may answer while reading.
        thread::scope(|scope| {
            let writer = scope.spawn(move || input.write_all(content));
            let output = child.wait_with_output()?;
            let written = writer.join().map_err(|_| "cannot write to the formatter")?;

            // A failed formatter may not have read everything.
            if output.status.success() {
                written?;
            }

            Ok(output)
        })
    }
}
