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
        assert_ne!(state, PoolDestroyState::Destroyed);
    }

    fn reap_locked(state: &mut PoolIdleState, now: DateTime<Utc>) {
        state.idle.retain(|entry| entry.expires_at > now);
    }
}

impl PoolStateStore for InMemoryPoolStateStore {
    fn try_take_idle(&self, pool_name: &str) -> Option<String> {
        let now = Utc::now();
        self.with_pool(pool_name, |state| {
            Self::reap_locked(state, now);
            if state.idle.is_empty() {
                return None;
            }
            // Oldest idle entry first (FIFO), matching the Redis list.
            Some(state.idle.remove(0).sandbox_id)
        })
    }

    fn put_idle(&self, pool_name: &str, sandbox_id: &str) {
        let ttl = self.resolve_idle_ttl(pool_name);
        let now = Utc::now();
        self.with_pool(pool_name, |state| {
            Self::reap_locked(state, now);
            state.idle.retain(|entry| entry.sandbox_id != sandbox_id);
            state.idle.push(IdleEntry {
                sandbox_id: sandbox_id.to_string(),
                inserted_at: now,
                expires_at: now + chrono::Duration::from_std(ttl).unwrap_or_default(),
            });
            if let Some(max_idle) = state.max_idle {
                while state.idle.len() as i64 > max_idle {
                    state.idle.remove(0);
                }
            }
        });
    }

    fn remove_idle(&self, pool_name: &str, sandbox_id: &str) {
        self.with_pool(pool_name, |state| {
            state.idle.retain(|entry| entry.sandbox_id != sandbox_id);
        });
    }

    fn try_acquire_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        let now = Utc::now();
        self.with_pool(pool_name, |state| {
            if let (Some(owner), Some(expires)) = (&state.primary_owner, state.primary_expires_at) {
                if expires > now && owner != owner_id {
                    return false;
                }
            }
            state.primary_owner = Some(owner_id.to_string());
            state.primary_expires_at =
                Some(now + chrono::Duration::from_std(ttl).unwrap_or_default());
            true
        })
    }

    fn renew_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        self.with_pool(pool_name, |state| {
            if state.primary_owner.as_deref() != Some(owner_id) {
                return false;
            }
            state.primary_expires_at =
                Some(Utc::now() + chrono::Duration::from_std(ttl).unwrap_or_default());
            true
        })
    }

    fn release_primary_lock(&self, pool_name: &str, owner_id: &str) {
        self.with_pool(pool_name, |state| {
            if state.primary_owner.as_deref() == Some(owner_id) {
                state.primary_owner = None;
                state.primary_expires_at = None;
            }
        });
    }

    fn reap_expired_idle(&self, pool_name: &str, now: DateTime<Utc>) {
        self.with_pool(pool_name, |state| Self::reap_locked(state, now));
    }

    fn snapshot_counters(&self, pool_name: &str) -> StoreCounters {
        let now = Utc::now();
        self.with_pool(pool_name, |state| {
            Self::reap_locked(state, now);
            StoreCounters {
                idle_count: state.idle.len() as i64,
                max_idle: state.max_idle,
                destroy_state: Some(state.destroy_state),
            }
        })
    }

    fn snapshot_idle_entries(&self, pool_name: &str) -> Vec<IdleEntry> {
        let now = Utc::now();
        self.with_pool(pool_name, |state| {
            Self::reap_locked(state, now);
            state.idle.clone()
        })
    }

    fn get_max_idle(&self, pool_name: &str) -> Option<i64> {
        self.with_pool(pool_name, |state| state.max_idle)
    }

    fn set_max_idle(&self, pool_name: &str, max_idle: i64) {
        self.with_pool(pool_name, |state| state.max_idle = Some(max_idle));
    }

    fn set_idle_entry_ttl(&self, pool_name: &str, idle_ttl: Duration) {
        self.with_pool(pool_name, |state| state.idle_ttl = Some(idle_ttl));
    }

    fn get_destroy_state(&self, pool_name: &str) -> PoolDestroyState {
        self.with_pool(pool_name, |state| state.destroy_state)
    }

    fn begin_destroy(&self, pool_name: &str, owner_id: &str) {
        self.with_pool(pool_name, |state| {
            state.destroy_state = PoolDestroyState::Destroying;
            state.destroy_owner = Some(owner_id.to_string());
        });
    }

    fn clear_pool_state(&self, pool_name: &str) {
        self.with_pool(pool_name, |state| {
            state.idle.clear();
            state.primary_owner = None;
            state.primary_expires_at = None;
        });
    }

    fn mark_destroyed(&self, pool_name: &str, owner_id: &str, state: PoolDestroyState) {
        self.with_pool(pool_name, |pool| {
            if pool.destroy_owner.as_deref() == Some(owner_id) {
                pool.destroy_state = state;
            }
        });
    }
}
