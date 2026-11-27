//! Port of `opensandbox/adapters/converter/metrics_model_converter.py`.

use serde_json::Value;

use crate::exceptions::{Result, SandboxException};
use crate::models::sandboxes::SandboxMetrics;

pub struct MetricsModelConverter;

impl MetricsModelConverter {
    pub fn parse_metrics(value: &Value) -> Result<SandboxMetrics> {
        serde_json::from_value(value.clone())
            .map_err(|error| SandboxException::new(format!("invalid metrics payload: {error}")))
    }
}
