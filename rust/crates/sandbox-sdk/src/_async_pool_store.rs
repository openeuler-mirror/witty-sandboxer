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

