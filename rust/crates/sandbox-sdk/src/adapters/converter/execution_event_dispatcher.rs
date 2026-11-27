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
        &self,
        handler: Option<&crate::models::execd::AsyncOutputHandler>,
        value: serde_json::Value,
    ) {
        if let Some(handler) = handler {
            handler(value).await;
        }
    }

    async fn handle_init(&mut self, node: &EventNode, timestamp: i64) {
        let init = ExecutionInit {
            id: node.text.clone().unwrap_or_default(),
            timestamp,
        };
        self.execution.id = Some(init.id.clone());
        let handler = self.handlers.as_ref().and_then(|h| h.on_init.clone());
        self.call(handler.as_ref(), serde_json::to_value(&init).unwrap_or_default())
            .await;
    }

    async fn handle_stdout(&mut self, node: &EventNode, timestamp: i64) {
        let message = OutputMessage {
            text: node.text.clone().unwrap_or_default(),
            timestamp,
            is_error: false,
        };
        if !self.skip_accumulation() {
            self.execution.logs.add_stdout(message.clone());
        }
        let handler = self.handlers.as_ref().and_then(|h| h.on_stdout.clone());
        self.call(handler.as_ref(), serde_json::to_value(&message).unwrap_or_default())
            .await;
    }

    async fn handle_stderr(&mut self, node: &EventNode, timestamp: i64) {
        let message = OutputMessage {
            text: node.text.clone().unwrap_or_default(),
            timestamp,
            is_error: true,
        };
        if !self.skip_accumulation() {
            self.execution.logs.add_stderr(message.clone());
        }
        let handler = self.handlers.as_ref().and_then(|h| h.on_stderr.clone());
        self.call(handler.as_ref(), serde_json::to_value(&message).unwrap_or_default())
            .await;
    }

    async fn handle_result(&mut self, node: &EventNode, timestamp: i64) {
        let text = node
            .results
            .as_ref()
            .map(|results| results.get_text())
            .unwrap_or_default();
        let result = ExecutionResult {
            text: Some(text),
            timestamp,
            extra_properties: Default::default(),
        };
        self.execution.add_result(result.clone());
        let handler = self.handlers.as_ref().and_then(|h| h.on_result.clone());
        self.call(handler.as_ref(), serde_json::to_value(&result).unwrap_or_default())
            .await;
    }

    async fn handle_error(&mut self, node: &EventNode, timestamp: i64) {
        let Some(error_data) = &node.error else {
            return;
        };
        let error = ExecutionError {
            name: error_data.name.clone().unwrap_or_default(),
            value: error_data.value.clone().unwrap_or_default(),
            timestamp,
            traceback: error_data.traceback.clone(),
        };
        self.execution.error = Some(error.clone());
        let handler = self.handlers.as_ref().and_then(|h| h.on_error.clone());
        self.call(handler.as_ref(), serde_json::to_value(&error).unwrap_or_default())
            .await;
    }

    async fn handle_execution_complete(&mut self, node: &EventNode, timestamp: i64) {
        let complete = ExecutionComplete {
            timestamp,
            execution_time_in_millis: node.execution_time_in_millis.unwrap_or(0),
        };
        self.execution.complete = Some(complete.clone());
        let handler = self
            .handlers
            .as_ref()
            .and_then(|h| h.on_execution_complete.clone());
        self.call(handler.as_ref(), serde_json::to_value(&complete).unwrap_or_default())
            .await;
    }
}
