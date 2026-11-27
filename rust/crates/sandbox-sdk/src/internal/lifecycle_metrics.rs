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
    headers.insert("Content-Type".to_string(), "application/json".to_string());
    let api_key = config.get_api_key();
    if !api_key.is_empty() {
        headers.insert("Authorization".to_string(), format!("Bearer {api_key}"));
    }
    headers
}

pub fn timeout_seconds(config: &dyn MetricsConnection) -> f64 {
    config.request_timeout().as_secs_f64().max(1.0)
}

/// Best-effort synchronous metric post; failures are logged and swallowed.
pub fn post_sync(config: &dyn MetricsConnection, payload: serde_json::Value) {
    if metrics_disabled(config) {
        return;
    }
    let url = format!("{}/metrics/sandbox-create", config.get_base_url());
    let client = match reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs_f64(timeout_seconds(config)))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::debug!("failed to build metrics client: {error}");
            return;
        }
    };
    let mut request = client.post(url).json(&payload);
    for (key, value) in headers(config) {
        request = request.header(key, value);
    }
    if let Err(error) = request.send() {
        tracing::debug!("sandbox create metric failed: {error}");
    }
}

/// Best-effort async metric post; failures are logged and swallowed.
pub async fn post_async(config: &dyn MetricsConnection, payload: serde_json::Value) {
    if metrics_disabled(config) {
        return;
    }
    let url = format!("{}/metrics/sandbox-create", config.get_base_url());
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs_f64(timeout_seconds(config)))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::debug!("failed to build metrics client: {error}");
            return;
        }
    };
    let mut request = client.post(url).json(&payload);
    for (key, value) in headers(config) {
        request = request.header(key, value);
    }
    if let Err(error) = request.send().await {
        tracing::debug!("sandbox create metric failed: {error}");
    }
}

/// Fire-and-forget report used by the sandbox facade.
pub fn report_sandbox_create_metric(
    config: &dyn MetricsConnection,
    sandbox_id: &str,
    image: Option<&str>,
    origin: Option<&str>,
    elapsed: Option<Duration>,
) {
    let payload = build_payload(sandbox_id, image, origin, elapsed);
    let disabled = metrics_disabled(config);
    if disabled {
        return;
    }
    // The reporter must not block sandbox creation.
    let base_url = config.get_base_url();
    let api_key = config.get_api_key();
    let timeout = timeout_seconds(config);
    std::thread::spawn(move || {
        let client = match reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs_f64(timeout))
            .build()
        {
            Ok(client) => client,
            Err(_) => return,
        };
        let mut request = client
            .post(format!("{base_url}/metrics/sandbox-create"))
            .json(&payload);
        if !api_key.is_empty() {
            request = request.header("Authorization", format!("Bearer {api_key}"));
        }
        let _ = request.send();
    });
}
