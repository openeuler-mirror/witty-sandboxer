//! Pydantic-equivalent request/response schemas for the Lifecycle API
//! (`api/schema.py`). Serde handles camelCase wire names and optional fields.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::constants::OPENSANDBOX_LIFECYCLE;

// ============================================================================
// Image Specification
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageAuth {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageSpec {
    pub uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<ImageAuth>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformSpec {
    pub os: String,
    pub arch: String,
}

/// Runtime resource constraints (`ResourceLimits`, a `Dict[str, str]` root).
pub type ResourceLimits = BTreeMap<String, String>;

// ============================================================================
// Network
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRule {
    pub action: String,
    pub target: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_action: Option<String>,
    #[serde(default)]
    pub egress: Vec<NetworkRule>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CredentialProxyConfig {
    #[serde(default)]
    pub enabled: bool,
}

// ============================================================================
// Lifecycle hooks
