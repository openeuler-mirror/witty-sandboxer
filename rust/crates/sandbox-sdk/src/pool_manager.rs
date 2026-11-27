//! Port of `opensandbox/pool_manager.py`
//! (`SandboxPoolManagerSync` / `SandboxPoolManagerAsync` destroy helpers).

use std::sync::Arc;

use crate::exceptions::{PoolDestroyIncompleteException, Result};
use crate::pool_types::{
    AsyncPoolStateStore, PoolConfig, PoolDestroyOptions, PoolDestroyResult, PoolDestroyState,
    PoolStateStore,
};

fn validate_destroy_options(options: &PoolDestroyOptions) -> Result<()> {
    options
        .validate()
        .map_err(|message| crate::exceptions::InvalidArgumentException::new(message).into())
}

/// Destroy a synchronous pool: drain idle entries, delete sandboxes, clear state.
pub fn destroy_sync<S: PoolStateStore>(
    store: &S,
    config: &PoolConfig,
    owner_id: &str,
    options: &PoolDestroyOptions,
    kill_sandbox: &dyn Fn(&str) -> bool,
) -> Result<PoolDestroyResult> {
    validate_destroy_options(options)?;
    let pool_name = &config.spec.pool_name;
    if store.get_destroy_state(pool_name) == PoolDestroyState::Destroyed {
        return Ok(PoolDestroyResult::default());
    }
    store.begin_destroy(pool_name, owner_id);

    let mut result = PoolDestroyResult::default();
    let entries = store.snapshot_idle_entries(pool_name);
    for entry in &entries {
        store.remove_idle(pool_name, &entry.sandbox_id);
        if options.delete_sandboxes && !kill_sandbox(&entry.sandbox_id) {
            result.incomplete += 1;
        } else {
            result.reclaimed += 1;
        }
    }
    if options.delete_state {
        store.clear_pool_state(pool_name);
    }
    if result.incomplete > 0 {
        return Err(PoolDestroyIncompleteException::new(format!(
            "{} sandboxes could not be deleted",
            result.incomplete
        ))
        .into());
    }
    store.mark_destroyed(pool_name, owner_id, PoolDestroyState::Destroyed);
    result.destroyed = 1;
    Ok(result)
}

/// Async destroy helper mirroring [`destroy_sync`].
pub async fn destroy_async<S: AsyncPoolStateStore>(
    store: &S,
    config: &PoolConfig,
    owner_id: &str,
    options: &PoolDestroyOptions,
    kill_sandbox: &(dyn Fn(String) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send>> + Send + Sync),
) -> Result<PoolDestroyResult> {
    validate_destroy_options(options)?;
    let pool_name = &config.spec.pool_name;
    if store.get_destroy_state(pool_name).await == PoolDestroyState::Destroyed {
        return Ok(PoolDestroyResult::default());
    }
    store.begin_destroy(pool_name, owner_id).await;

    let mut result = PoolDestroyResult::default();
    let entries = store.snapshot_idle_entries(pool_name).await;
    for entry in entries {
        store.remove_idle(pool_name, &entry.sandbox_id).await;
        if options.delete_sandboxes && !kill_sandbox(entry.sandbox_id.clone()).await {
            result.incomplete += 1;
        } else {
            result.reclaimed += 1;
        }
    }
    if options.delete_state {
        store.clear_pool_state(pool_name).await;
    }
    if result.incomplete > 0 {
        return Err(PoolDestroyIncompleteException::new(format!(
            "{} sandboxes could not be deleted",
            result.incomplete
        ))
        .into());
    }
    store
        .mark_destroyed(pool_name, owner_id, PoolDestroyState::Destroyed)
        .await;
    result.destroyed = 1;
    Ok(result)
}

/// Convenience wrapper bundling a store with its config.
pub struct SandboxPoolManagerAsync {
    pub store: Arc<dyn AsyncPoolStateStore>,
    pub config: PoolConfig,
    pub owner_id: String,
}

impl SandboxPoolManagerAsync {
    pub fn new(store: Arc<dyn AsyncPoolStateStore>, config: PoolConfig) -> Self {
        Self {
            store,
            config,
            owner_id: uuid::Uuid::new_v4().to_string(),
        }
    }
}
