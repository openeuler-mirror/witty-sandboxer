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
    }

    async fn release_primary_lock(&self, pool_name: &str, owner_id: &str) {
        let keys = vec![self.pool_key(pool_name, "primary")];
        let args = vec![owner_id.to_string()];
        self.redis
            .eval("-- TODO(rust-rewrite): _RELEASE_LOCK_LUA", &keys, &args)
            .await;
    }

    async fn reap_expired_idle(&self, pool_name: &str, _now: DateTime<Utc>) {
        let keys = vec![self.pool_key(pool_name, "idle")];
        self.redis
            .eval("-- TODO(rust-rewrite): _REAP_IDLE_LUA", &keys, &[])
            .await;
    }

    async fn snapshot_counters(&self, pool_name: &str) -> StoreCounters {
        let entries = self.snapshot_idle_entries(pool_name).await;
        StoreCounters {
            idle_count: entries.len() as i64,
            max_idle: self.get_max_idle(pool_name).await,
            destroy_state: Some(self.get_destroy_state(pool_name).await),
        }
    }

    async fn snapshot_idle_entries(&self, pool_name: &str) -> Vec<IdleEntry> {
        let now = Utc::now();
        self.redis
            .lrange(&self.pool_key(pool_name, "idle"), 0, -1)
            .await
            .into_iter()
            .map(|sandbox_id| IdleEntry {
                sandbox_id,
                inserted_at: now,
                expires_at: now,
            })
            .collect()
    }

    async fn get_max_idle(&self, pool_name: &str) -> Option<i64> {
        self.redis
            .hgetall(&self.pool_key(pool_name, "meta"))
            .await
            .get("max_idle")
            .and_then(|value| value.parse().ok())
    }

    async fn set_max_idle(&self, pool_name: &str, max_idle: i64) {
        self.redis
            .hset(&self.pool_key(pool_name, "meta"), "max_idle", &max_idle.to_string())
            .await;
    }

    async fn set_idle_entry_ttl(&self, pool_name: &str, idle_ttl: Duration) {
        self.redis
            .hset(
                &self.pool_key(pool_name, "meta"),
                "idle_ttl_ms",
                &idle_ttl.as_millis().to_string(),
            )
            .await;
    }

    async fn get_destroy_state(&self, pool_name: &str) -> PoolDestroyState {
        match self
            .redis
            .hgetall(&self.pool_key(pool_name, "destroy"))
            .await
            .get("state")
            .map(String::as_str)
        {
            Some("destroying") => PoolDestroyState::Destroying,
            Some("destroyed") => PoolDestroyState::Destroyed,
            _ => PoolDestroyState::Active,
        }
    }

    async fn begin_destroy(&self, pool_name: &str, owner_id: &str) {
        self.redis
            .hset(&self.pool_key(pool_name, "destroy"), "state", "destroying")
            .await;
        self.redis
            .hset(&self.pool_key(pool_name, "destroy"), "owner", owner_id)
            .await;
    }

    async fn clear_pool_state(&self, pool_name: &str) {
        self.redis
            .del(&[
                self.pool_key(pool_name, "idle"),
                self.pool_key(pool_name, "primary"),
            ])
            .await;
    }

    async fn mark_destroyed(&self, pool_name: &str, owner_id: &str, state: PoolDestroyState) {
        let destroy_key = self.pool_key(pool_name, "destroy");
        let owner = self.redis.hgetall(&destroy_key).await.get("owner").cloned();
        if owner.as_deref() == Some(owner_id) {
            let value = match state {
                PoolDestroyState::Destroyed => "destroyed",
                _ => "destroying",
            };
            self.redis.hset(&destroy_key, "state", value).await;
        }
    }
}
