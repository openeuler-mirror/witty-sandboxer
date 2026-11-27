//! Synchronous connection configuration (`config/connection_sync.py`).
//!
//! Rust has no blocking/async transport split; this type reuses
//! [`ConnectionConfig`] and exposes blocking client construction for the
//! `sync` module facade.

use std::collections::HashMap;
use std::time::Duration;

use crate::config::connection::ConnectionConfig;
use crate::exceptions::Result;

pub const ENV_API_KEY: &str = "OPEN_SANDBOX_API_KEY";
pub const ENV_DOMAIN: &str = "OPEN_SANDBOX_DOMAIN";
pub const DEFAULT_DOMAIN: &str = "localhost:8080";
pub const API_VERSION: &str = "v1";

#[derive(Debug, Clone)]
pub struct ConnectionConfigSync {
    pub inner: ConnectionConfig,
    pub client: Option<reqwest::blocking::Client>,
    pub owns_transport: bool,
}

impl Default for ConnectionConfigSync {
    fn default() -> Self {
        Self {
            inner: ConnectionConfig::default(),
            client: None,
            owns_transport: false,
        }
