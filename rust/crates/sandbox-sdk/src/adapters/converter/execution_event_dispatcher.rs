//! Port of `opensandbox/adapters/converter/execution_event_dispatcher.py`.

use crate::adapters::converter::event_node::EventNode;
use crate::models::execd::{
    Execution, ExecutionComplete, ExecutionError, ExecutionHandlers, ExecutionInit,
    ExecutionResult, OutputMessage,
};

/// Dispatches stream events into an [`Execution`] and optional handlers.
pub struct ExecutionEventDispatcher {
    pub execution: Execution,
    pub handlers: Option<ExecutionHandlers>,
}

impl ExecutionEventDispatcher {
    pub fn new(execution: Execution, handlers: Option<ExecutionHandlers>) -> Self {
        Self {
            execution,
            handlers,
        }
    }

    pub async fn dispatch(&mut self, node: EventNode) {
        let timestamp = node.timestamp;
        match node.type_.as_str() {
            "stdout" => self.handle_stdout(&node, timestamp).await,
            "stderr" => self.handle_stderr(&node, timestamp).await,
            "result" => self.handle_result(&node, timestamp).await,
            "error" => self.handle_error(&node, timestamp).await,
            "execution_complete" => self.handle_execution_complete(&node, timestamp).await,
            "init" => self.handle_init(&node, timestamp).await,
            "execution_count" => {
                if let Some(count) = node.execution_count {
                    self.execution.execution_count = Some(count);
                }
            }
            _ => {}
        }
    }

    fn skip_accumulation(&self) -> bool {
        self.handlers
            .as_ref()
            .map(|handlers| handlers.skip_accumulation)
            .unwrap_or(false)
    }

    async fn call(
