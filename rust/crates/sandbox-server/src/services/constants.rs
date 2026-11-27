//! Shared constants for sandbox services (`services/constants.py`).

pub use crate::constants::OPENSANDBOX_LIFECYCLE;

pub const RESERVED_LABEL_PREFIX: &str = "opensandbox.io/";

pub const SANDBOX_ID_LABEL: &str = "opensandbox.io/id";
pub const SANDBOX_EXPIRES_AT_LABEL: &str = "opensandbox.io/expires-at";
pub const SANDBOX_MANUAL_CLEANUP_LABEL: &str = "opensandbox.io/manual-cleanup";
pub const SANDBOX_PLATFORM_OS_LABEL: &str = "opensandbox.io/platform-os";
pub const SANDBOX_PLATFORM_ARCH_LABEL: &str = "opensandbox.io/platform-arch";
pub const SANDBOX_SNAPSHOT_ID_LABEL: &str = "opensandbox.io/snapshot-id";
pub const SANDBOX_EMBEDDING_PROXY_PORT_LABEL: &str = "opensandbox.io/embedding-proxy-port";
pub const SANDBOX_HTTP_PORT_LABEL: &str = "opensandbox.io/http-port";
pub const SANDBOX_OSSFS_MOUNTS_LABEL: &str = "opensandbox.io/ossfs-mounts";
pub const SANDBOX_MANAGED_VOLUMES_LABEL: &str = "opensandbox.io/volume-managed-by";
pub const OPEN_SANDBOX_INGRESS_HEADER: &str = "OpenSandbox-Ingress-To";
pub const OPEN_SANDBOX_EGRESS_AUTH_HEADER: &str = "OPENSANDBOX-EGRESS-AUTH";
pub const OPEN_SANDBOX_ORIGIN_HEADER: &str = "OPEN-SANDBOX-ORIGIN";
pub const SANDBOX_ORIGIN_TEMPLATE: &str = "template";
pub const SANDBOX_EGRESS_AUTH_TOKEN_METADATA_KEY: &str = "opensandbox.io/egress-auth-token";
pub const OPEN_SANDBOX_SECURE_ACCESS_HEADER: &str = "OpenSandbox-Secure-Access";
pub const SANDBOX_SECURE_ACCESS_TOKEN_METADATA_KEY: &str = "opensandbox.io/secure-access-token";

pub const EGRESS_RULES_ENV: &str = "OPENSANDBOX_EGRESS_RULES";
pub const EGRESS_MODE_ENV: &str = "OPENSANDBOX_EGRESS_MODE";
pub const OPENSANDBOX_EGRESS_TOKEN: &str = "OPENSANDBOX_EGRESS_TOKEN";
pub const OPENSANDBOX_EGRESS_MITMPROXY_TRANSPARENT: &str = "OPENSANDBOX_EGRESS_MITMPROXY_TRANSPARENT";
pub const OPENSANDBOX_EGRESS_SANDBOX_ID: &str = "OPENSANDBOX_EGRESS_SANDBOX_ID";
pub const OTEL_EXPORTER_OTLP_ENDPOINT: &str = "OTEL_EXPORTER_OTLP_ENDPOINT";

pub const EGRESS_ENV_PREFIX: &str = "OPENSANDBOX_EGRESS_";
pub const OPENSANDBOX_EGRESS_MITMPROXY_SSL_INSECURE: &str = "OPENSANDBOX_EGRESS_MITMPROXY_SSL_INSECURE";
pub const OPENSANDBOX_EGRESS_MITMPROXY_EXTRA_PORTS: &str = "OPENSANDBOX_EGRESS_MITMPROXY_EXTRA_PORTS";
pub const OPENSANDBOX_EGRESS_CREDENTIAL_VAULT_TRUSTED_PROXY_CIDRS: &str =
    "OPENSANDBOX_EGRESS_CREDENTIAL_VAULT_TRUSTED_PROXY_CIDRS";
pub const OPENSANDBOX_EGRESS_CREDENTIAL_VAULT_REQUIRE_SCOPED_MATCH: &str =
    "OPENSANDBOX_EGRESS_CREDENTIAL_VAULT_REQUIRE_SCOPED_MATCH";

pub const OPENSANDBOX_RUNTIME_VOLUME_NAME: &str = "opensandbox-bin";
pub const OPENSANDBOX_RUNTIME_MOUNT_PATH: &str = "/opt/opensandbox";

/// Environment variables the egress sidecar accepts (allow-list).
pub const ALLOWED_EGRESS_ENV_VARS: &[&str] = &[
    "OPENSANDBOX_EGRESS_LOG_LEVEL",
    "OPENSANDBOX_EGRESS_DNS_UPSTREAM_TIMEOUT",
    OPENSANDBOX_EGRESS_MITMPROXY_SSL_INSECURE,
    OPENSANDBOX_EGRESS_MITMPROXY_TRANSPARENT,
    OPENSANDBOX_EGRESS_MITMPROXY_EXTRA_PORTS,
    "OPENSANDBOX_EGRESS_DENY_WEBHOOK",
