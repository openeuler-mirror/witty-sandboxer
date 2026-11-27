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

    // ------------------------------------------------------------------
    // Data rendering
    // ------------------------------------------------------------------

    pub fn print_json(&self, data: &Value) {
        println!(
            "{}",
            serde_json::to_string_pretty(data).unwrap_or_else(|_| "null".into())
        );
    }

    /// Minimal YAML emitter for the JSON subset used by CLI output.
    pub fn print_yaml(&self, data: &Value) {
        println!("{}", to_yaml(data, 0));
    }

    pub fn print_dict(&self, data: &Value) {
        match self.fmt {
            OutputFormat::Json => self.print_json(data),
            OutputFormat::Yaml => self.print_yaml(data),
            OutputFormat::Table => self.print_kv_table(data),
        }
    }

    pub fn print_rows(&self, rows: &[Value], columns: &[&str]) {
        match self.fmt {
            OutputFormat::Json => self.print_json(&Value::Array(rows.to_vec())),
            OutputFormat::Yaml => self.print_yaml(&Value::Array(rows.to_vec())),
            OutputFormat::Table => self.print_table(rows, columns),
        }
    }

    pub fn print_text(&self, text: &str) {
        println!("{text}");
    }

    fn print_kv_table(&self, data: &Value) {
        let Some(map) = data.as_object() else {
            self.print_json(data);
            return;
        };
        for (key, value) in map {
            println!("{key}\t{}", render_cell(value));
        }
    }

    fn print_table(&self, rows: &[Value], columns: &[&str]) {
        let mut widths: Vec<usize> = columns.iter().map(|c| c.len()).collect();
        for row in rows {
            for (idx, col) in columns.iter().enumerate() {
                let len = render_cell(row.get(*col).unwrap_or(&Value::Null)).chars().count();
                if len > widths[idx] {
                    widths[idx] = len;
                }
            }
        }

        let header: Vec<String> = columns
            .iter()
            .zip(&widths)
            .map(|(c, w)| format!("{:<width$}", c.to_uppercase(), width = w))
            .collect();
        println!("{}", header.join("  "));

        for row in rows {
            let cells: Vec<String> = columns
                .iter()
                .zip(&widths)
                .map(|(col, w)| {
                    format!(
                        "{:<width$}",
                        render_cell(row.get(*col).unwrap_or(&Value::Null)),
                        width = w
                    )
                })
                .collect();
            println!("{}", cells.join("  "));
        }
    }
}

fn status_value(title: &str) -> Value {
    Value::String(title.to_string())
}

fn render_cell(value: &Value) -> String {
    match value {
        Value::Null => "-".into(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Emit a YAML subset (maps, sequences, scalars) with two-space indentation.
fn to_yaml(value: &Value, indent: usize) -> String {
    let pad = " ".repeat(indent);
    match value {
        Value::Object(map) => map
            .iter()
            .map(|(k, v)| match v {
                Value::Object(_) | Value::Array(_) if !is_empty_container(v) => {
                    format!("{pad}{k}:\n{}", to_yaml(v, indent + 2))
                }
                _ => format!("{pad}{k}: {}", scalar(v)),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::Object(_) | Value::Array(_) if !is_empty_container(item) => {
                    format!("{pad}-\n{}", to_yaml(item, indent + 2))
                }
                _ => format!("{pad}- {}", scalar(item)),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        other => format!("{pad}{}", scalar(other)),
    }
}

fn is_empty_container(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

fn scalar(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
