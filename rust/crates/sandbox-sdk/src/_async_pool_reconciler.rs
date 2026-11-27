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
