use crate::tools::{ToolContext, ToolOperation};
use standardizer_common::tools::Tool;
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

/// A tool operation executing on its own thread.
pub(crate) struct RunningOperation {
    operation: ToolOperation,
    receiver: Receiver<Result<String, String>>,
}

impl RunningOperation {
    pub(crate) fn start(operation: ToolOperation, tool: Tool, context: ToolContext) -> Self {
        let (sender, receiver) = mpsc::channel();

        thread::spawn(move || {
            let _ = sender.send(operation.execute(tool, &context));
        });

        Self {
            operation,
            receiver,
        }
    }

    /// The outcome of the operation, once it is over.
    pub(crate) fn outcome(&self) -> Option<Result<String, String>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(
                "L’opération s’est interrompue de manière inattendue".to_owned(),
            )),
        }
    }

    pub(crate) fn label(&self) -> &'static str {
        self.operation.progress_label()
    }
}
