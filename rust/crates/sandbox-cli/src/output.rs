//! Output formatting (`output.py`): table, JSON and YAML renderers.
//!
//! Python uses `rich`. The Rust port keeps the same three formats without a
//! styling dependency: JSON/YAML are emitted verbatim and the table renderer is
//! a fixed-width ASCII table.

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Json,
    Yaml,
}

impl OutputFormat {
    pub fn parse(fmt: &str) -> Self {
        match fmt.to_lowercase().as_str() {
            "json" => OutputFormat::Json,
            "yaml" | "yml" => OutputFormat::Yaml,
            _ => OutputFormat::Table,
        }
    }
}

/// Renders command results in the selected format.
#[derive(Debug, Clone)]
pub struct OutputFormatter {
    pub fmt: OutputFormat,
    pub color: bool,
}

impl OutputFormatter {
    pub fn new(fmt: &str, color: bool) -> Self {
        Self {
            fmt: OutputFormat::parse(fmt),
            color,
        }
    }

    // ------------------------------------------------------------------
    // Status messages
    // ------------------------------------------------------------------

    pub fn success(&self, msg: &str) {
        self.status("ok", "✅", msg);
