//! Port of `opensandbox/adapters/endpoint_cache.py`.
//!
//! Python coalesces concurrent misses through per-key `asyncio.Event`s; the
//! Rust port keeps the TTL/LRU semantics and deduplicates with a per-cache
//! mutex (simpler, still avoids duplicate in-flight fetches per key).

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

use crate::exceptions::Result;
use crate::models::sandboxes::SandboxEndpoint;

pub const DEFAULT_ENDPOINT_CACHE_TTL: f64 = 600.0;
pub const DEFAULT_ENDPOINT_CACHE_SIZE: usize = 1024;

/// Cache key: `(sandbox_id, port, use_server_proxy, expires)`.
pub type EndpointKey = (String, u16, bool, Option<i64>);

struct Entry {
    endpoint: SandboxEndpoint,
    inserted_at: Instant,
    expires_at: Option<Instant>,
}

/// TTL + size bounded cache for resolved sandbox endpoints.
pub struct AsyncEndpointCache {
    maxsize: usize,
    ttl: Duration,
    entries: Vec<(EndpointKey, Entry)>,
    locks: Mutex<HashMap<EndpointKey, Arc<Mutex<()>>>>,
}

impl AsyncEndpointCache {
    pub fn new(maxsize: usize, ttl: Duration) -> Self {
        Self {
            maxsize: maxsize.max(1),
            ttl,
            entries: Vec::new(),
            locks: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&mut self, key: &EndpointKey) -> Option<SandboxEndpoint> {
        let now = Instant::now();
        if let Some(index) = self
            .entries
            .iter()
            .position(|(candidate, _)| candidate == key)
        {
            let expired = self.entries[index]
                .1
                .expires_at
                .map(|deadline| deadline <= now)
                .unwrap_or(false);
            if expired {
                self.entries.remove(index);
                return None;
            }
            // LRU: move to the back on hit.
            let pair = self.entries.remove(index);
            let endpoint = pair.1.endpoint.clone();
            self.entries.push(pair);
            return Some(endpoint);
        }
        None
    }

    pub fn put(&mut self, key: EndpointKey, endpoint: SandboxEndpoint) {
        self.entries.retain(|(candidate, _)| candidate != &key);
        if self.entries.len() >= self.maxsize {
            self.entries.remove(0);
        }
        self.entries.push((
            key,
            Entry {
                endpoint,
                inserted_at: Instant::now(),
                expires_at: Some(Instant::now() + self.ttl),
            },
        ));
    }

    pub fn invalidate(&mut self, sandbox_id: &str) {
        self.entries
            .retain(|((candidate, _, _, _), _)| candidate != sandbox_id);
    }

    fn lock_for(&self, key: &EndpointKey) -> Arc<Mutex<()>> {
        // Called while `locks` is held by the caller.
        Arc::new(Mutex::new(()))
    }

    /// Return a cached endpoint or run `fetch` once and cache the result.
    pub async fn get_or_fetch<F, Fut>(&mut self, key: EndpointKey, fetch: F) -> Result<SandboxEndpoint>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<SandboxEndpoint>>,
    {
        if let Some(endpoint) = self.get(&key) {
            return Ok(endpoint);
        }
        let lock = {
            let mut locks = self.locks.lock().await;
            locks
                .entry(key.clone())
                .or_insert_with(|| Arc::new(Mutex::new(())))
                .clone()
        };
        let _guard = lock.lock().await;
        if let Some(endpoint) = self.get(&key) {
            return Ok(endpoint);
        }
        let endpoint = fetch().await?;
        self.put(key, endpoint.clone());
        Ok(endpoint)
    }
}
