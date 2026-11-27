//! Port of `opensandbox/async_redis_pool_store.py` (`AsyncRedisPoolStateStore`).
//!
//! Same key layout and Lua scripts as the sync store; the redis driver exposes
//! async methods.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::pool_types::{
    AsyncPoolStateStore, IdleEntry, PoolDestroyState, StoreCounters,
};
use crate::redis_pool_store::DEFAULT_KEY_PREFIX;

/// Minimal async Redis surface required by the store.
#[async_trait]
pub trait AsyncRedisClient: Send + Sync {
    async fn eval(&self, script: &str, keys: &[String], args: &[String]) -> Option<String>;
    async fn lrange(&self, key: &str, start: i64, stop: i64) -> Vec<String>;
    async fn hgetall(&self, key: &str) -> std::collections::HashMap<String, String>;
    async fn hset(&self, key: &str, field: &str, value: &str);
    async fn del(&self, keys: &[String]);
}

pub struct AsyncRedisPoolStateStore {
    redis: std::sync::Arc<dyn AsyncRedisClient>,
    key_prefix: String,
}

impl AsyncRedisPoolStateStore {
    pub fn new(
        redis: std::sync::Arc<dyn AsyncRedisClient>,
        key_prefix: impl Into<String>,
    ) -> Self {
        Self {
            redis,
            key_prefix: key_prefix.into(),
        }
    }

    fn pool_key(&self, pool_name: &str, suffix: &str) -> String {
        format!("{}:{}:{}", self.key_prefix, pool_name, suffix)
    }
}

impl Default for AsyncRedisPoolStateStore {
    fn default() -> Self {
        Self {
            // Placeholder; callers must supply a driver.
            redis: std::sync::Arc::new(NoopRedis),
            key_prefix: DEFAULT_KEY_PREFIX.to_string(),
        }
    }
}

struct NoopRedis;

#[async_trait]
impl AsyncRedisClient for NoopRedis {
    async fn eval(&self, _script: &str, _keys: &[String], _args: &[String]) -> Option<String> {
        None
    }
    async fn lrange(&self, _key: &str, _start: i64, _stop: i64) -> Vec<String> {
        Vec::new()
    }
    async fn hgetall(&self, _key: &str) -> std::collections::HashMap<String, String> {
        Default::default()
    }
    async fn hset(&self, _key: &str, _field: &str, _value: &str) {}
    async fn del(&self, _keys: &[String]) {}
}

#[async_trait]
impl AsyncPoolStateStore for AsyncRedisPoolStateStore {
    async fn try_take_idle(&self, pool_name: &str) -> Option<String> {
        let keys = vec![self.pool_key(pool_name, "idle")];
        self.redis
            .eval("-- TODO(rust-rewrite): _TAKE_IDLE_LUA", &keys, &[])
            .await
    }

    async fn put_idle(&self, pool_name: &str, sandbox_id: &str) {
        tracing::debug!(pool = pool_name, sandbox = sandbox_id, "async redis put_idle TODO");
    }

    async fn remove_idle(&self, pool_name: &str, sandbox_id: &str) {
        tracing::debug!(pool = pool_name, sandbox = sandbox_id, "async redis remove_idle TODO");
    }

    async fn try_acquire_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        let keys = vec![self.pool_key(pool_name, "primary")];
        let args = vec![owner_id.to_string(), ttl.as_millis().to_string()];
        self.redis
            .eval("-- TODO(rust-rewrite): _ACQUIRE_LOCK_LUA", &keys, &args)
            .await
            .as_deref()
            == Some("1")
    }

    async fn renew_primary_lock(&self, pool_name: &str, owner_id: &str, ttl: Duration) -> bool {
        let keys = vec![self.pool_key(pool_name, "primary")];
        let args = vec![owner_id.to_string(), ttl.as_millis().to_string()];
        self.redis
            .eval("-- TODO(rust-rewrite): _RENEW_LOCK_LUA", &keys, &args)
            .await
            .as_deref()
            == Some("1")
