//! Port of `opensandbox/_pool_store.py` (`InMemoryPoolStateStore`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::pool_types::{
    IdleEntry, PoolDestroyState, PoolStateStore, StoreCounters,
};

#[derive(Debug, Default)]
struct PoolIdleState {
    idle: Vec<IdleEntry>,
    max_idle: Option<i64>,
    idle_ttl: Option<Duration>,
    destroy_state: PoolDestroyState,
    destroy_owner: Option<String>,
    primary_owner: Option<String>,
    primary_expires_at: Option<DateTime<Utc>>,
}

/// Thread-safe in-memory implementation of [`PoolStateStore`].
#[derive(Debug, Clone, Default)]
pub struct InMemoryPoolStateStore {
    pools: Arc<Mutex<HashMap<String, PoolIdleState>>>,
}

impl InMemoryPoolStateStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn with_pool<R>(&self, pool_name: &str, f: impl FnOnce(&mut PoolIdleState) -> R) -> R {
        let mut pools = self.pools.lock().unwrap_or_else(|error| error.into_inner());
        let state = pools.entry(pool_name.to_string()).or_default();
        f(state)
    }

    fn resolve_idle_ttl(&self, pool_name: &str) -> Duration {
        self.with_pool(pool_name, |state| {
            state.idle_ttl.unwrap_or(Duration::from_secs(300))
        })
    }

    fn reject_if_destroyed(&self, pool_name: &str) {
        let state = self.with_pool(pool_name, |state| state.destroy_state);
