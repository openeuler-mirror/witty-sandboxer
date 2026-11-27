//! Port of `opensandbox/_async_pool_store.py` (`InMemoryAsyncPoolStateStore`).
//!
//! The async store shares the same mutex-protected state as the sync store;
//! operations are wrapped in `tokio::task::spawn_blocking`-free async methods
//! because the critical sections are short.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::_pool_store::InMemoryPoolStateStore;
use crate::pool_types::{AsyncPoolStateStore, IdleEntry, PoolDestroyState, PoolStateStore, StoreCounters};

#[derive(Debug, Clone, Default)]
pub struct InMemoryAsyncPoolStateStore {
    inner: InMemoryPoolStateStore,
}

impl InMemoryAsyncPoolStateStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl AsyncPoolStateStore for InMemoryAsyncPoolStateStore {
    async fn try_take_idle(&self, pool_name: &str) -> Option<String> {
        self.inner.try_take_idle(pool_name)
    }

    async fn put_idle(&self, pool_name: &str, sandbox_id: &str) {
        self.inner.put_idle(pool_name, sandbox_id)
    }

    async fn remove_idle(&self, pool_name: &str, sandbox_id: &str) {
        self.inner.remove_idle(pool_name, sandbox_id)
    }

    async fn try_acquire_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        self.inner.try_acquire_primary_lock(pool_name, owner_id, ttl)
    }

    async fn renew_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        self.inner.renew_primary_lock(pool_name, owner_id, ttl)
    }

    async fn release_primary_lock(&self, pool_name: &str, owner_id: &str) {
        self.inner.release_primary_lock(pool_name, owner_id)
    }

    async fn reap_expired_idle(&self, pool_name: &str, now: DateTime<Utc>) {
        self.inner.reap_expired_idle(pool_name, now)
    }

    async fn snapshot_counters(&self, pool_name: &str) -> StoreCounters {
        self.inner.snapshot_counters(pool_name)
    }

    async fn snapshot_idle_entries(&self, pool_name: &str) -> Vec<IdleEntry> {
        self.inner.snapshot_idle_entries(pool_name)
