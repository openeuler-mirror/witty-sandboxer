//! Port of `opensandbox/adapters/isolated_filesystem_adapter.py`.
//!
//! The isolated-session filesystem reuses the execd filesystem endpoints with
//! per-session routing headers.

use std::collections::HashMap;

use crate::adapters::filesystem_adapter::FilesystemAdapter;
use crate::config::ConnectionConfig;
use crate::models::sandboxes::SandboxEndpoint;
use crate::services::filesystem::Filesystem;

/// Wrap a [`FilesystemAdapter`] with the isolated session headers.
pub fn build_isolated_filesystem(
    config: ConnectionConfig,
    endpoint: SandboxEndpoint,
    session_id: &str,
) -> std::sync::Arc<dyn Filesystem> {
    let mut headers = HashMap::new();
    headers.insert(
        "OPEN-SANDBOX-ISOLATED-SESSION-ID".to_string(),
        session_id.to_string(),
    );
    std::sync::Arc::new(
        FilesystemAdapter::new(config, endpoint).with_headers(headers),
    )
}
