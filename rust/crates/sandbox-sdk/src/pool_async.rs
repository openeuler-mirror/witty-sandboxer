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
                    if let Err(error) = self
                        .store
                        .put_idle(&self.config.spec.pool_name, &sandbox.sandbox_id)
                        .await
                    {
                        let _ = error;
                    }
                    created.push(sandbox.sandbox_id);
                }
                Err(error) => {
                    tracing::warn!(%error, "pool warmup create failed");
                    break;
                }
            }
        }
        tracing::debug!(created = created.len(), "pool warmup finished");
    }

    async fn create_sandbox(&self) -> Result<Sandbox> {
        self.manager
            .create(SandboxCreateOptions {
                image: Some(crate::models::sandboxes::SandboxImageSpec::new(
                    &self.config.spec.image,
                )),
                timeout: Some(self.config.spec.idle_ttl.max(Duration::from_secs(60))),
                ..Default::default()
            })
            .await
    }

    /// Acquire a sandbox, honouring the configured [`AcquirePolicy`].
    pub async fn acquire(&self, policy: AcquirePolicy) -> Result<Sandbox> {
        {
            let state = self.state.lock().await;
            match *state {
                PoolState::Running => {}
                PoolState::Destroyed => return Err(PoolDestroyedException::new("pool destroyed").into()),
                _ => return Err(PoolNotRunningException::new("pool is not running").into()),
            }
        }
        let attempts = crate::pool_types::effective_max_idle_attempts(
            policy,
            self.config.max_acquire_retries,
        );
        for _ in 0..attempts.max(1) {
            if let Some(sandbox_id) = self.store.try_take_idle(&self.config.spec.pool_name).await {
                let config = self.manager.connection_config().clone();
                return Sandbox::connect(
                    &sandbox_id,
                    Some(config),
                    self.config.spec.acquire_timeout,
                    Duration::from_millis(200),
                    true,
                )
                .await;
            }
            if !policy_falls_through_to_direct_create(policy) {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
        if policy_falls_through_to_direct_create(policy) {
            return self.create_sandbox().await;
        }
        Err(PoolEmptyException::new("pool has no idle sandboxes").into())
    }

    pub async fn resize(&self, max_idle: usize) -> Result<()> {
        let mut config = self.config.clone();
        config.spec.max_idle = max_idle;
        self.store
            .set_max_idle(&config.spec.pool_name, max_idle as i64)
            .await;
        Ok(())
    }

    pub async fn release_all_idle(&self) -> Result<u32> {
        self.release_idle().await
    }

    pub async fn release_all_idle_parallel(&self, _max_workers: usize) -> Result<u32> {
        self.release_idle().await
    }

    async fn release_idle(&self) -> Result<u32> {
        let pool_name = &self.config.spec.pool_name;
        let entries = self.store.snapshot_idle_entries(pool_name).await;
        let mut released = 0;
        for entry in entries {
            self.store.remove_idle(pool_name, &entry.sandbox_id).await;
            if self.manager.kill_sandbox(&entry.sandbox_id).await.is_ok() {
                released += 1;
            }
        }
        Ok(released)
    }

    pub async fn snapshot(&self) -> PoolSnapshot {
        let entries = self.store.snapshot_idle_entries(&self.config.spec.pool_name).await;
        let counters = self.store.snapshot_counters(&self.config.spec.pool_name).await;
        let state = *self.state.lock().await;
        PoolSnapshot {
            idle: entries,
            counters,
            state: Some(state),
        }
    }

    pub async fn snapshot_idle_entries(&self) -> Vec<IdleEntry> {
        self.store
            .snapshot_idle_entries(&self.config.spec.pool_name)
            .await
    }

    pub async fn shutdown(&self, graceful: bool) -> Result<()> {
        {
            let mut state = self.state.lock().await;
            *state = PoolState::Stopping;
        }
        if let Some(tx) = self.stop_tx.lock().await.take() {
            let _ = tx.send(true);
        }
        if let Some(handle) = self.reconcile_task.lock().await.take() {
            if graceful {
                let _ = tokio::time::timeout(Duration::from_secs(5), handle).await;
            } else {
                handle.abort();
            }
        }
        let _ = self.release_idle().await;
        *self.state.lock().await = PoolState::Stopped;
        Ok(())
    }

    /// Mark the pool destroyed after state cleanup (used by `pool_manager`).
    pub async fn mark_destroyed(&self) {
        *self.state.lock().await = PoolState::Destroyed;
    }
}
