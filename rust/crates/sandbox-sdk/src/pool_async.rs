//! Port of `opensandbox/pool_async.py` (`SandboxPoolAsync`).
//!
//! Warm pool: a background reconciler keeps `max_idle` sandboxes ready; callers
//! either take an idle entry or fall through to direct creation.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;

use crate::_async_pool_reconciler::run_reconcile_loop;
use crate::exceptions::{
    PoolDestroyedException, PoolEmptyException, PoolNotRunningException, Result,
};
use crate::manager::SandboxManager;
use crate::pool_types::{
    policy_falls_through_to_direct_create, AcquirePolicy, AsyncPoolStateStore, IdleEntry,
    PoolConfig, PoolSnapshot, PoolState,
};
use crate::sandbox::{Sandbox, SandboxCreateOptions};

/// Async warm pool.
pub struct SandboxPoolAsync {
    config: PoolConfig,
    store: Arc<dyn AsyncPoolStateStore>,
    manager: Arc<SandboxManager>,
    state: Mutex<PoolState>,
    owner_id: String,
    stop_tx: Mutex<Option<tokio::sync::watch::Sender<bool>>>,
    reconcile_task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl SandboxPoolAsync {
    pub fn new(
        config: PoolConfig,
        store: Arc<dyn AsyncPoolStateStore>,
        manager: Arc<SandboxManager>,
    ) -> Self {
        let owner_id = uuid::Uuid::new_v4().to_string();
        Self {
            config,
            store,
            manager,
            state: Mutex::new(PoolState::NotStarted),
            owner_id,
            stop_tx: Mutex::new(None),
