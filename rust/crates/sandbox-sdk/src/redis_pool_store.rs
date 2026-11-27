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
