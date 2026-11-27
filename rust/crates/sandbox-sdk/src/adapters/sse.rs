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
            self.decided = true;
            // Bare `{` / `[` means a legacy JSON frame, not a `field: value` line.
            self.legacy = trimmed.starts_with('{') || trimmed.starts_with('[');
        }
        if !self.legacy {
            return std::mem::take(&mut self.buffer);
        }
        let mut out = String::new();
        while let Some(index) = self.buffer.find('\n') {
            let line = self.buffer[..index].trim_end_matches('\r').to_string();
            self.buffer.drain(..=index);
            if line.trim().is_empty() {
                continue;
            }
            out.push_str("data: ");
            out.push_str(&line);
            out.push('\n');
        }
        out
    }

    /// Flush any trailing buffered legacy frame.
    pub fn finish(&mut self) -> String {
        if self.legacy && !self.buffer.trim().is_empty() {
            let line = self.buffer.trim().to_string();
            self.buffer.clear();
            return format!("data: {line}\n");
        }
        std::mem::take(&mut self.buffer)
    }
}

/// Parse a complete SSE block (`\n\n`-delimited) into an [`SseEvent`].
pub fn parse_sse_block(block: &str) -> SseEvent {
    let mut event = SseEvent::default();
    let mut data_lines: Vec<&str> = Vec::new();
    for line in block.lines() {
        if line.starts_with(':') || line.trim().is_empty() {
            continue;
        }
        let (field, value) = match line.split_once(':') {
            Some((field, value)) => (field, value.strip_prefix(' ').unwrap_or(value)),
            None => (line, ""),
        };
