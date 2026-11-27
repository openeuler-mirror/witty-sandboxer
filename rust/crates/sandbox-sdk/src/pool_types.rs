//! Port of `opensandbox/pool_types.py`.
//!
//! Pool enums, config records and state-store traits shared by the sync and
//! async pools, the reconcilers and the Redis/in-memory stores.

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Policy used when an acquire cannot be served from idle entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquirePolicy {
    /// Fail with `PoolEmptyException` instead of creating directly.
    Strict,
    /// Create directly when idle entries are exhausted.
    Fallthrough,
    /// Retry the store a few times before falling through.
    Retry,
}

pub fn effective_max_idle_attempts(policy: AcquirePolicy, max_acquire_retries: i32) -> i32 {
    match policy {
        AcquirePolicy::Strict => max_acquire_retries.max(1),
        AcquirePolicy::Fallthrough => 1,
        AcquirePolicy::Retry => max_acquire_retries.max(1),
    }
}

pub fn policy_falls_through_to_direct_create(policy: AcquirePolicy) -> bool {
    matches!(policy, AcquirePolicy::Fallthrough | AcquirePolicy::Retry)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolState {
    NotStarted,
    Running,
    Stopping,
    Stopped,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolLifecycleState {
    Created,
    Starting,
    Running,
    Stopping,
    Stopped,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PoolDestroyState {
    #[default]
    Active,
    Destroying,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolDestroyStrategy {
    Graceful,
    Force,
}

#[derive(Debug, Clone)]
pub struct PoolDestroyOptions {
    pub strategy: PoolDestroyStrategy,
    pub drain_timeout: Duration,
    pub delete_sandboxes: bool,
    pub delete_state: bool,
}

impl Default for PoolDestroyOptions {
    fn default() -> Self {
        Self {
            strategy: PoolDestroyStrategy::Graceful,
            drain_timeout: Duration::from_secs(30),
            delete_sandboxes: true,
            delete_state: true,
        }
    }
}

impl PoolDestroyOptions {
    pub fn validate(&self) -> Result<(), String> {
        if self.strategy == PoolDestroyStrategy::Graceful && self.drain_timeout.is_zero() {
            return Err("graceful destroy requires a positive drain timeout".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct PoolDestroyResult {
    pub destroyed: u32,
    pub reclaimed: u32,
    pub incomplete: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdleEntry {
    pub sandbox_id: String,
    pub inserted_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct StoreCounters {
    pub idle_count: i64,
    pub max_idle: Option<i64>,
    pub destroy_state: Option<PoolDestroyState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakeIdleResult {
    pub sandbox_id: Option<String>,
    pub idle_remaining: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PooledSandboxCreateReason {
    Warmup,
    DirectCreate,
    AcquireFallthrough,
}

#[derive(Debug, Clone)]
pub struct PooledSandboxCreateContext {
    pub pool_name: String,
    pub reason: PooledSandboxCreateReason,
    pub generation: u64,
    pub leader_epoch: u64,
}

#[derive(Debug, Clone, Default)]
pub struct PoolSnapshot {
    pub idle: Vec<IdleEntry>,
    pub counters: StoreCounters,
    pub state: Option<PoolState>,
}

/// Creation parameters shared by both pool flavours.
#[derive(Debug, Clone)]
pub struct PoolCreationSpec {
    pub pool_name: String,
    pub image: String,
    pub max_idle: usize,
    pub idle_ttl: Duration,
    pub acquire_timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct PoolConfig {
    pub spec: PoolCreationSpec,
    pub acquire_policy: AcquirePolicy,
    pub max_acquire_retries: i32,
    pub reconcile_interval: Duration,
    pub primary_lock_ttl: Duration,
}

impl PoolConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.spec.pool_name.trim().is_empty() {
            return Err("pool_name must not be blank".into());
        }
        if self.spec.image.trim().is_empty() {
            return Err("image must not be blank".into());
        }
        if self.spec.idle_ttl.is_zero() {
            return Err("idle_ttl must be positive".into());
        }
        Ok(())
    }

    pub fn with_max_idle(&self, max_idle: usize) -> Self {
        let mut config = self.clone();
        config.spec.max_idle = max_idle;
        config
    }
}

pub type AsyncPoolConfig = PoolConfig;

/// Synchronous pool state store (`PoolStateStore` Protocol).
pub trait PoolStateStore: Send + Sync {
    fn try_take_idle(&self, pool_name: &str) -> Option<String>;
    fn put_idle(&self, pool_name: &str, sandbox_id: &str);
    fn remove_idle(&self, pool_name: &str, sandbox_id: &str);
    fn try_acquire_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool;
    fn renew_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool;
    fn release_primary_lock(&self, pool_name: &str, owner_id: &str);
    fn reap_expired_idle(&self, pool_name: &str, now: DateTime<Utc>);
    fn snapshot_counters(&self, pool_name: &str) -> StoreCounters;
    fn snapshot_idle_entries(&self, pool_name: &str) -> Vec<IdleEntry>;
    fn get_max_idle(&self, pool_name: &str) -> Option<i64>;
    fn set_max_idle(&self, pool_name: &str, max_idle: i64);
    fn set_idle_entry_ttl(&self, pool_name: &str, idle_ttl: Duration);
    fn get_destroy_state(&self, pool_name: &str) -> PoolDestroyState;
    fn begin_destroy(&self, pool_name: &str, owner_id: &str);
    fn clear_pool_state(&self, pool_name: &str);
    fn mark_destroyed(&self, pool_name: &str, owner_id: &str, state: PoolDestroyState);
}

/// Async pool state store (`AsyncPoolStateStore` Protocol).
#[async_trait::async_trait]
pub trait AsyncPoolStateStore: Send + Sync {
    async fn try_take_idle(&self, pool_name: &str) -> Option<String>;
    async fn put_idle(&self, pool_name: &str, sandbox_id: &str);
    async fn remove_idle(&self, pool_name: &str, sandbox_id: &str);
    async fn try_acquire_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool;
    async fn renew_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool;
    async fn release_primary_lock(&self, pool_name: &str, owner_id: &str);
    async fn reap_expired_idle(&self, pool_name: &str, now: DateTime<Utc>);
    async fn snapshot_counters(&self, pool_name: &str) -> StoreCounters;
    async fn snapshot_idle_entries(&self, pool_name: &str) -> Vec<IdleEntry>;
    async fn get_max_idle(&self, pool_name: &str) -> Option<i64>;
    async fn set_max_idle(&self, pool_name: &str, max_idle: i64);
    async fn set_idle_entry_ttl(&self, pool_name: &str, idle_ttl: Duration);
    async fn get_destroy_state(&self, pool_name: &str) -> PoolDestroyState;
    async fn begin_destroy(&self, pool_name: &str, owner_id: &str);
    async fn clear_pool_state(&self, pool_name: &str);
    async fn mark_destroyed(&self, pool_name: &str, owner_id: &str, state: PoolDestroyState);
}

/// Default acquire minimum remaining TTL cap (60s).
pub const DEFAULT_ACQUIRE_MIN_REMAINING_TTL_CAP: Duration = Duration::from_secs(60);

pub fn default_acquire_min_remaining_ttl(idle_timeout: Duration) -> Duration {
    if idle_timeout.is_zero() {
        return Duration::ZERO;
    }
    let half = idle_timeout / 2;
    half.min(DEFAULT_ACQUIRE_MIN_REMAINING_TTL_CAP)
}

/// Take an idle entry only when it has at least `min_remaining_ttl` left.
pub fn try_take_idle_with_min_ttl<S: PoolStateStore>(
    store: &S,
    pool_name: &str,
    min_remaining_ttl: Duration,
) -> Option<String> {
    let now = Utc::now();
    for entry in store.snapshot_idle_entries(pool_name) {
        let remaining = entry.expires_at - now;
        if remaining >= chrono::Duration::from_std(min_remaining_ttl).unwrap_or_default() {
            store.remove_idle(pool_name, &entry.sandbox_id);
            return Some(entry.sandbox_id);
        }
    }
    None
}
