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
        self.consecutive_failures += count;
        self.last_error = error_message;
        let backoff = (1u64 << self.consecutive_failures.min(6)) * 250;
        self.backoff_until =
            Some(Utc::now() + chrono::Duration::milliseconds(backoff as i64));
    }

    pub fn is_backoff_active(&self, now: Option<DateTime<Utc>>) -> bool {
        let now = now.unwrap_or_else(Utc::now);
        self.backoff_until.map(|until| until > now).unwrap_or(false)
    }
}

/// Execute one reconcile tick.
pub fn run_reconcile_tick<S: PoolStateStore>(
    store: &S,
    config: &PoolConfig,
    owner_id: &str,
    state: &mut ReconcileState,
    on_discard_sandbox: &dyn Fn(&str),
) {
    let pool_name = &config.spec.pool_name;
    if state.is_backoff_active(None) {
        return;
    }
    store.reap_expired_idle(pool_name, Utc::now());

    let is_primary = store.try_acquire_primary_lock(
        pool_name,
        owner_id,
        config.primary_lock_ttl.max(Duration::from_secs(1)),
    );
    if !is_primary {
        state.record_success();
        return;
    }
    shrink_excess_idle(store, config, on_discard_sandbox);
    state.record_success();
}

fn shrink_excess_idle<S: PoolStateStore>(
    store: &S,
    config: &PoolConfig,
    on_discard_sandbox: &dyn Fn(&str),
) {
    let pool_name = &config.spec.pool_name;
    let max_idle = store
        .get_max_idle(pool_name)
        .map(|value| value.max(0) as usize)
        .unwrap_or(config.spec.max_idle);
    let mut entries = store.snapshot_idle_entries(pool_name);
    while entries.len() > max_idle {
        let entry = entries.remove(0);
        store.remove_idle(pool_name, &entry.sandbox_id);
        on_discard_sandbox(&entry.sandbox_id);
    }
}

/// Default reconcile interval used when `PoolConfig` leaves it unset.
pub const RECONCILE_INTERVAL_SECONDS: f64 = 1.0;
