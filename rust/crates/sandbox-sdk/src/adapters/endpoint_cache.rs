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
