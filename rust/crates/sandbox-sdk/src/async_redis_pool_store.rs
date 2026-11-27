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
