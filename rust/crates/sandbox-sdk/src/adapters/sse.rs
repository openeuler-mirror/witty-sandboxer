//! Port of `opensandbox/adapters/sse.py` (SSE parsing + legacy JSON frames).

use crate::exceptions::{Result, SandboxException};

/// One parsed SSE event.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
    pub id: Option<String>,
    pub retry: Option<u64>,
}

impl SseEvent {
    pub fn is_empty(&self) -> bool {
        self.data.is_empty() && self.event.is_none()
    }
}

/// Normalizes execd's legacy bare-JSON frames into SSE `data:` frames.
///
/// Older execd builds emit one JSON object per line without the `data:` prefix;
/// the Python `_LegacyJsonSseNormalizer` detects the first character and
/// rewrites the payload so the regular SSE parser can consume it.
#[derive(Debug, Default)]
pub struct LegacyJsonSseNormalizer {
    decided: bool,
    legacy: bool,
    buffer: String,
}

impl LegacyJsonSseNormalizer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed a chunk; returns the text to hand to the SSE parser.
    pub fn feed(&mut self, chunk: &str) -> String {
        self.buffer.push_str(chunk);
        if !self.decided {
            let trimmed = self.buffer.trim_start();
            if trimmed.is_empty() {
                return String::new();
            }
