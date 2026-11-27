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
            reconcile_task: Mutex::new(None),
        }
    }

    pub fn config(&self) -> &PoolConfig {
        &self.config
    }

    pub async fn start(&self) -> Result<()> {
        {
            let mut state = self.state.lock().await;
            if *state == PoolState::Running {
                return Ok(());
            }
            *state = PoolState::Running;
        }
        // Best-effort warmup: fill to max_idle in the background.
        self.warmup(self.config.spec.max_idle).await;

        let pool_name = self.config.spec.pool_name.clone();
        let store = self.store.clone();
        let config = self.config.clone();
        let owner_id = self.owner_id.clone();
        let manager = self.manager.clone();
        let discard: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |sandbox_id: &str| {
            let manager = manager.clone();
            let sandbox_id = sandbox_id.to_string();
            tokio::spawn(async move {
                let _ = manager.kill_sandbox(&sandbox_id).await;
            });
        });
        let (tx, rx) = tokio::sync::watch::channel(false);
        let handle = tokio::spawn(async move {
            tracing::debug!(pool = %pool_name, "pool reconcile loop started");
            run_reconcile_loop(store, config, owner_id, discard, rx).await;
        });
        *self.stop_tx.lock().await = Some(tx);
        *self.reconcile_task.lock().await = Some(handle);
        Ok(())
    }

    async fn warmup(&self, count: usize) {
        let mut created = Vec::new();
        for _ in 0..count {
            match self.create_sandbox().await {
                Ok(sandbox) => {
