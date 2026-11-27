//! Port of `opensandbox/internal/lifecycle_metrics.py`.
//!
//! Posts sandbox-creation metrics to the lifecycle API unless metrics are
//! disabled (`OPENSANDBOX_DISABLE_METRICS` env var or config flag).

use std::collections::HashMap;
use std::time::Duration;

pub const DISABLE_METRICS_ENV: &str = "OPENSANDBOX_DISABLE_METRICS";

/// Minimal view of the connection config needed by the reporter.
pub trait MetricsConnection: Send + Sync {
    fn get_api_key(&self) -> String;
    fn get_base_url(&self) -> String;
    fn request_timeout(&self) -> Duration;
    fn metrics_disabled(&self) -> bool;
}

pub fn env_metrics_disabled() -> bool {
    match std::env::var(DISABLE_METRICS_ENV) {
        Ok(value) => {
            let value = value.trim().to_ascii_lowercase();
            !(value.is_empty() || value == "0" || value == "false" || value == "no")
        }
        Err(_) => false,
    }
}

pub fn metrics_disabled(config: &dyn MetricsConnection) -> bool {
    config.metrics_disabled() || env_metrics_disabled()
}

pub fn build_payload(
    sandbox_id: &str,
    image: Option<&str>,
    origin: Option<&str>,
    elapsed: Option<Duration>,
) -> serde_json::Value {
    serde_json::json!({
        "sandboxId": sandbox_id,
        "image": image,
        "origin": origin,
        "durationMs": elapsed.map(|value| value.as_millis() as u64),
    })
}

pub fn headers(config: &dyn MetricsConnection) -> HashMap<String, String> {
    let mut headers = HashMap::new();
