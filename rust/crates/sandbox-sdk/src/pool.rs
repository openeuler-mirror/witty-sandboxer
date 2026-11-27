//! Port of `opensandbox/pool.py`.
//!
//! Python's `pool.py` is the public entry point re-exporting the async pool and
//! the pool configuration types.

pub use crate::pool_async::SandboxPoolAsync;
pub use crate::pool_types::{AcquirePolicy, PoolConfig, PoolSnapshot, PoolState};

/// Async pool is the canonical implementation; the sync facade lives in
/// [`crate::sync::pool::SandboxPoolSync`].
pub type SandboxPool = SandboxPoolAsync;
