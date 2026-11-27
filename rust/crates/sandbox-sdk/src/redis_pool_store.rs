//! Port of `opensandbox/redis_pool_store.py` (`RedisPoolStateStore`).
//!
//! The Python store executes Lua scripts against a `redis.Redis` client. The
//! Rust rewrite defines the same key layout and wraps an abstract Redis client
//! so the concrete driver (`redis` crate, `fred`, ...) stays a caller choice.

use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::pool_types::{
    IdleEntry, PoolDestroyState, PoolStateStore, StoreCounters, TakeIdleResult,
};

pub const DEFAULT_KEY_PREFIX: &str = "opensandbox:pool";

/// Minimal Redis surface required by the store.
pub trait RedisClient: Send + Sync {
    fn eval(&self, script: &str, keys: &[String], args: &[String]) -> Option<String>;
    fn lrange(&self, key: &str, start: i64, stop: i64) -> Vec<String>;
    fn hgetall(&self, key: &str) -> std::collections::HashMap<String, String>;
    fn hset(&self, key: &str, field: &str, value: &str);
    fn del(&self, keys: &[String]);
    fn pexpire(&self, key: &str, millis: i64);
}

/// Lua-assisted, multi-process safe pool state store.
pub struct RedisPoolStateStore {
    redis: std::sync::Arc<dyn RedisClient>,
    key_prefix: String,
}

impl RedisPoolStateStore {
    pub fn new(redis: std::sync::Arc<dyn RedisClient>, key_prefix: impl Into<String>) -> Self {
        Self {
            redis,
            key_prefix: key_prefix.into(),
        }
    }

    fn pool_key(&self, pool_name: &str, suffix: &str) -> String {
        format!("{}:{}:{}", self.key_prefix, pool_name, suffix)
    }

    /// `KEYS[1]` idle list, `ARGV[1]` min remaining TTL in millis.
    ///
    /// TODO(rust-rewrite): port the Lua body from `redis_pool_store.py`
    /// (`_TAKE_IDLE_LUA`) once a Redis driver is selected.
    pub fn try_take_idle_min_ttl(
        &self,
        pool_name: &str,
        min_remaining_ttl: Duration,
    ) -> TakeIdleResult {
        let keys = vec![self.pool_key(pool_name, "idle")];
        let args = vec![min_remaining_ttl.as_millis().to_string()];
        let result = self
            .redis
            .eval("-- TODO(rust-rewrite): _TAKE_IDLE_LUA", &keys, &args);
        decode_take_idle_result(result)
    }
}

pub fn decode_take_idle_result(result: Option<String>) -> TakeIdleResult {
    let Some(result) = result else {
        return TakeIdleResult {
            sandbox_id: None,
            idle_remaining: 0,
        };
    };
    let mut parts = result.splitn(2, ':');
    let sandbox_id = parts.next().filter(|value| !value.is_empty());
    let idle_remaining = parts
        .next()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    TakeIdleResult {
        sandbox_id: sandbox_id.map(|value| value.to_string()),
        idle_remaining,
    }
}

impl PoolStateStore for RedisPoolStateStore {
    fn try_take_idle(&self, pool_name: &str) -> Option<String> {
        self.try_take_idle_min_ttl(pool_name, Duration::ZERO).sandbox_id
    }

    fn put_idle(&self, pool_name: &str, _sandbox_id: &str) {
        // TODO(rust-rewrite): fenced Lua write (destroy-state aware).
        tracing::debug!(pool = pool_name, "redis put_idle not yet implemented");
    }

    fn remove_idle(&self, pool_name: &str, _sandbox_id: &str) {
        tracing::debug!(pool = pool_name, "redis remove_idle not yet implemented");
    }

    fn try_acquire_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        let keys = vec![self.pool_key(pool_name, "primary")];
        let args = vec![owner_id.to_string(), ttl.as_millis().to_string()];
        self.redis
            .eval("-- TODO(rust-rewrite): _ACQUIRE_LOCK_LUA", &keys, &args)
            .as_deref()
            == Some("1")
    }

    fn renew_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        let keys = vec![self.pool_key(pool_name, "primary")];
        let args = vec![owner_id.to_string(), ttl.as_millis().to_string()];
        self.redis
            .eval("-- TODO(rust-rewrite): _RENEW_LOCK_LUA", &keys, &args)
            .as_deref()
            == Some("1")
    }

    fn release_primary_lock(&self, pool_name: &str, owner_id: &str) {
        let keys = vec![self.pool_key(pool_name, "primary")];
        let args = vec![owner_id.to_string()];
        self.redis
            .eval("-- TODO(rust-rewrite): _RELEASE_LOCK_LUA", &keys, &args);
    }

    fn reap_expired_idle(&self, pool_name: &str, _now: DateTime<Utc>) {
        let keys = vec![self.pool_key(pool_name, "idle")];
        self.redis
            .eval("-- TODO(rust-rewrite): _REAP_IDLE_LUA", &keys, &[]);
    }

    fn snapshot_counters(&self, pool_name: &str) -> StoreCounters {
        let entries = self.snapshot_idle_entries(pool_name);
        StoreCounters {
            idle_count: entries.len() as i64,
            max_idle: self.get_max_idle(pool_name),
            destroy_state: Some(self.get_destroy_state(pool_name)),
        }
    }

    fn snapshot_idle_entries(&self, pool_name: &str) -> Vec<IdleEntry> {
        let now = Utc::now();
        self.redis
            .lrange(&self.pool_key(pool_name, "idle"), 0, -1)
            .into_iter()
            .map(|sandbox_id| IdleEntry {
                sandbox_id,
                inserted_at: now,
                expires_at: now,
            })
            .collect()
    }

    fn get_max_idle(&self, pool_name: &str) -> Option<i64> {
        self.redis
            .hgetall(&self.pool_key(pool_name, "meta"))
            .get("max_idle")
            .and_then(|value| value.parse().ok())
    }

    fn set_max_idle(&self, pool_name: &str, max_idle: i64) {
        self.redis
            .hset(&self.pool_key(pool_name, "meta"), "max_idle", &max_idle.to_string());
    }

    fn set_idle_entry_ttl(&self, pool_name: &str, idle_ttl: Duration) {
        self.redis.hset(
            &self.pool_key(pool_name, "meta"),
            "idle_ttl_ms",
            &idle_ttl.as_millis().to_string(),
