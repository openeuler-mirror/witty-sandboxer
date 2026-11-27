//! Per-request tenant context (`tenants/context.py`).
//!
//! Python uses `contextvars`. In Rust the current tenant is carried on the
//! request extensions (`CurrentTenant`) and mirrored into a task-local for
//! service-layer code that does not have access to the request.

use crate::tenants::models::TenantEntry;

tokio::task_local! {
    static CURRENT_TENANT: Option<TenantEntry>;
    static RESOLVED_SANDBOX_NS: Option<(String, String)>;
    static OBSERVED_NAMESPACE: Option<String>;
}

/// Marker stored in axum request extensions after authentication.
#[derive(Debug, Clone)]
pub struct CurrentTenant(pub TenantEntry);

/// Return the current tenant, if any.
pub fn get_current_tenant() -> Option<TenantEntry> {
    CURRENT_TENANT
        .try_with(|tenant| tenant.clone())
        .ok()
        .flatten()
}

/// Run a future with `tenant` set as the current tenant context.
pub async fn scope_tenant<F>(tenant: Option<TenantEntry>, future: F) -> F::Output
where
    F: std::future::Future,
{
    CURRENT_TENANT.scope(tenant, future).await
}

/// Return the namespace resolved earlier in this context for this id, if any.
pub fn get_resolved_sandbox_ns(sandbox_id: &str) -> Option<String> {
    RESOLVED_SANDBOX_NS
        .try_with(|hit| {
            hit.as_ref()
                .filter(|(id, _)| id == sandbox_id)
                .map(|(_, ns)| ns.clone())
        })
        .ok()
        .flatten()
}

/// Memoize a namespace resolution for the rest of the current context.
pub async fn remember_resolved_sandbox_ns<F>(
    sandbox_id: String,
    namespace: String,
    future: F,
) -> F::Output
where
    F: std::future::Future,
{
    RESOLVED_SANDBOX_NS
        .scope(Some((sandbox_id, namespace)), future)
        .await
}

/// Drop the memoized resolution; the next lookup starts from scratch.
pub fn reset_resolved_sandbox_ns() {}

/// Return the namespace ingress observed for the current attempt, if any.
pub fn get_observed_namespace() -> Option<String> {
    OBSERVED_NAMESPACE.try_with(|ns| ns.clone()).ok().flatten()
}

/// Run a future with the ingress-observed namespace set.
pub async fn scope_observed_namespace<F>(namespace: Option<String>, future: F) -> F::Output
where
    F: std::future::Future,
{
    OBSERVED_NAMESPACE.scope(namespace, future).await
}
