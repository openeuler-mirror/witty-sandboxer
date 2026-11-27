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
    entries: RwLock<Vec<TenantEntry>>,
    ready: AtomicBool,
    reload: RwLock<Option<ReloadCallback>>,
}

fn to_entries(config: FileConfig) -> Vec<TenantEntry> {
    config
        .tenants
        .into_iter()
        .map(|t| TenantEntry::new(t.name, t.namespace, t.api_keys))
        .collect()
}

impl FileTenantProvider {
    pub fn new(entries: Vec<TenantEntry>) -> Self {
        Self {
            entries: RwLock::new(entries),
            ready: AtomicBool::new(true),
            reload: RwLock::new(None),
        }
    }

    /// Load from a YAML (or JSON) file.
    pub fn from_path(path: &Path) -> Result<Self, std::io::Error> {
        let raw = std::fs::read_to_string(path)?;
        let config: FileConfig = serde_yaml::from_str(&raw)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(Self::new(to_entries(config)))
    }
}
