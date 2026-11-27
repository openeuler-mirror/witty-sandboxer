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
