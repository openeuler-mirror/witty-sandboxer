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
    }

    pub fn info(&self, msg: &str) {
        self.status("info", "ℹ️ ", msg);
    }

    pub fn warning(&self, msg: &str) {
        self.status("warning", "⚠️ ", msg);
    }

    pub fn error(&self, msg: &str) {
        self.status("error", "❌", msg);
    }

    fn status(&self, status: &str, icon: &str, msg: &str) {
        match self.fmt {
            OutputFormat::Json => {
                self.print_json(&serde_json::json!({ "status": status, "message": msg }))
            }
            OutputFormat::Yaml => {
                self.print_yaml(&serde_json::json!({ "status": status, "message": msg }))
            }
            OutputFormat::Table => println!("  {icon} {msg}"),
        }
    }

    /// Print an error with a bold header and message (`error_panel`).
    pub fn error_panel(&self, msg: &str, title: &str) {
        match self.fmt {
            OutputFormat::Json => self.print_json(
                &serde_json::json!({ "error": status_value(title), "message": msg }),
            ),
            OutputFormat::Yaml => self.print_yaml(
                &serde_json::json!({ "error": status_value(title), "message": msg }),
            ),
            OutputFormat::Table => {
                eprintln!("\n  {title}");
                eprintln!("  {}", "─".repeat(title.chars().count() + 2));
                for line in msg.lines() {
                    eprintln!("  {line}");
                }
                eprintln!();
            }
        }
    }

