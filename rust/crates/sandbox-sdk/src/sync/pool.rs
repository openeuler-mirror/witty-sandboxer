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
