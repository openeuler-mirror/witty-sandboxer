//! Port of `opensandbox/_async_pool_reconciler.py`.

use std::time::Duration;

use chrono::Utc;

use crate::_pool_reconciler::ReconcileState;
use crate::pool_types::{AsyncPoolStateStore, PoolConfig};

/// Async variant of `run_reconcile_tick`.
pub async fn run_async_reconcile_tick<S: AsyncPoolStateStore>(
    store: &S,
    config: &PoolConfig,
    owner_id: &str,
    state: &mut ReconcileState,
    on_discard_sandbox: &(dyn Fn(&str) + Send + Sync),
) {
    let pool_name = &config.spec.pool_name;
    if state.is_backoff_active(None) {
        return;
    }
    store.reap_expired_idle(pool_name, Utc::now()).await;

    let is_primary = store
        .try_acquire_primary_lock(
            pool_name,
            owner_id,
            config.primary_lock_ttl.max(Duration::from_secs(1)),
        )
        .await;
    if !is_primary {
        state.record_success();
        return;
    }
    shrink_excess_idle(store, config, on_discard_sandbox).await;
    state.record_success();
}

async fn shrink_excess_idle<S: AsyncPoolStateStore>(
    store: &S,
    config: &PoolConfig,
    on_discard_sandbox: &(dyn Fn(&str) + Send + Sync),
) {
    let pool_name = &config.spec.pool_name;
    let max_idle = store
        .get_max_idle(pool_name)
        .await
        .map(|value| value.max(0) as usize)
        .unwrap_or(config.spec.max_idle);
    let mut entries = store.snapshot_idle_entries(pool_name).await;
    while entries.len() > max_idle {
        let entry = entries.remove(0);
        store.remove_idle(pool_name, &entry.sandbox_id).await;
        on_discard_sandbox(&entry.sandbox_id);
    }
}

/// Start a background reconcile loop (caller owns the task handle).
pub async fn run_reconcile_loop<S: AsyncPoolStateStore + 'static>(
    store: std::sync::Arc<S>,
    config: PoolConfig,
    owner_id: String,
    on_discard_sandbox: std::sync::Arc<dyn Fn(&str) + Send + Sync>,
    mut stop: tokio::sync::watch::Receiver<bool>,
) {
    let mut state = ReconcileState::default();
    let interval = config.reconcile_interval.max(Duration::from_millis(100));
    loop {
        tokio::select! {
            changed = stop.changed() => {
                if changed.is_err() || *stop.borrow() {
                    break;
                }
            }
            _ = tokio::time::sleep(interval) => {
                run_async_reconcile_tick(
                    store.as_ref(),
                    &config,
                    &owner_id,
                    &mut state,
                    on_discard_sandbox.as_ref(),
                ).await;
            }
        }
    }
}
