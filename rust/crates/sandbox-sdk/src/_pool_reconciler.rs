//! Port of `opensandbox/_pool_reconciler.py`.
//!
//! One reconcile tick reaps expired idle entries, then (when this process owns
//! the primary lock) shrinks excess idle entries and replenishes the pool.

use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::pool_types::{PoolConfig, PoolStateStore};

#[derive(Debug, Clone, Default)]
pub struct ReconcileState {
    pub consecutive_failures: u32,
    pub last_error: Option<String>,
    pub backoff_until: Option<DateTime<Utc>>,
}

impl ReconcileState {
    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
        self.last_error = None;
        self.backoff_until = None;
    }

    pub fn record_failure(&mut self, error_message: Option<String>) {
        self.record_failures(1, error_message);
    }

    pub fn record_failures(&mut self, count: u32, error_message: Option<String>) {
