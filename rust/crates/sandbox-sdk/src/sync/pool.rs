//! Port of `opensandbox/sync/pool.py` (`SandboxPoolSync`).
//!
//! Python's sync pool owns a dedicated scheduler thread, a warmup executor and
//! a private asyncio loop. The Rust port keeps the canonical async reconciler
//! (`SandboxPoolAsync`) and exposes a blocking wrapper over it. The dedicated
//! scheduler/heartbeat threads and the primary-lock lease bookkeeping are listed
//! as follow-ups; the observable pool API (start/acquire/resize/release/
//! snapshot/shutdown) is preserved.

use std::sync::Arc;

use crate::_async_pool_store::InMemoryAsyncPoolStore;
use crate::exceptions::Result;
use crate::manager::SandboxManager;
use crate::pool_async::SandboxPoolAsync;
use crate::pool_types::{AcquirePolicy, IdleEntry, PoolConfig, PoolSnapshot, PoolState};
use crate::sandbox::Sandbox;
use crate::sync::block_on;
use crate::sync::sandbox::SandboxSync;

/// Blocking warm pool (`SandboxPoolSync`).
pub struct SandboxPoolSync {
    inner: SandboxPoolAsync,
}

impl SandboxPoolSync {
    /// Build a pool over the canonical async state store.
    ///
    /// TODO(rust-rewrite): Python accepts a synchronous `PoolStateStore` and
    /// wraps it in an executor. Once a sync store adapter lands, this
    /// constructor should accept `Arc<dyn PoolStateStore>`.
    pub fn new(
        config: PoolConfig,
        manager: Arc<SandboxManager>,
        store: Option<Arc<dyn crate::pool_types::AsyncPoolStateStore>>,
    ) -> Self {
        let store = store.unwrap_or_else(|| Arc::new(InMemoryAsyncPoolStore::default()));
        Self {
            inner: SandboxPoolAsync::new(config, store, manager),
        }
    }

    pub fn config(&self) -> &PoolConfig {
        self.inner.config()
    }

    pub fn as_async(&self) -> &SandboxPoolAsync {
        &self.inner
    }

    pub fn state(&self) -> PoolState {
        block_on(self.inner.snapshot()).state.unwrap_or(PoolState::NotStarted)
    }

    pub fn start(&self) -> Result<()> {
        block_on(self.inner.start())
    }

    pub fn acquire(&self, policy: AcquirePolicy) -> Result<SandboxSync> {
        block_on(self.inner.acquire(policy)).map(SandboxSync::from_async)
    }
