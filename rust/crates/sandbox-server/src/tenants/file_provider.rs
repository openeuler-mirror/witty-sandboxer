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

impl TenantProvider for FileTenantProvider {
    fn lookup(&self, api_key: &str) -> Result<Option<TenantEntry>, TenantProviderUnavailable> {
        let entries = self.entries.read().map_err(|_| {
            TenantProviderUnavailable("tenant config lock poisoned".into())
        })?;
        Ok(entries
            .iter()
            .find(|entry| entry.api_keys.iter().any(|k| k == api_key))
            .cloned())
    }

    fn list_tenants(&self) -> Vec<TenantEntry> {
        self.entries.read().map(|e| e.clone()).unwrap_or_default()
    }

    fn supports_enumeration(&self) -> bool {
        true
    }

    fn ready(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    fn on_reload(&self, callback: ReloadCallback) {
        if let Ok(mut slot) = self.reload.write() {
            *slot = Some(callback);
        }
    }
}
