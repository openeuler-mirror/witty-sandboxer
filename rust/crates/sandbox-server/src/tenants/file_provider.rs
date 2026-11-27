//! File-backed tenant provider (`tenants/file_provider.py`).
//!
//! Loads a tenant list from a YAML/JSON config file at startup and serves
//! lookups from memory. File-backed providers enumerate their full set, so
//! `supports_enumeration()` returns true.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::RwLock;

use serde::Deserialize;

use crate::tenants::models::TenantEntry;
use crate::tenants::provider::{ReloadCallback, TenantProvider, TenantProviderUnavailable};

#[derive(Debug, Clone, Deserialize)]
struct FileTenant {
    name: String,
    namespace: String,
    #[serde(default)]
    api_keys: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FileConfig {
    #[serde(default)]
    tenants: Vec<FileTenant>,
}

/// Tenant provider backed by a static config file.
pub struct FileTenantProvider {
