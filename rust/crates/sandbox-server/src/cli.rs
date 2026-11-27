//! Server command-line entry point (`cli.py`).
//!
//! Python uses `argparse` with two subcommands (`init-config`,
//! `migrate-snapshots`) and otherwise starts uvicorn. The Rust port mirrors the
//! same surface with `clap`: `main` starts the axum server, and the subcommands
//! generate a config template or migrate snapshot records.

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use crate::config::{resolve_config_path, CONFIG_ENV_VAR};
use crate::repositories::snapshots::migrate::{
    migrate_sqlite_snapshots_to_postgresql, DEFAULT_SQLITE_SNAPSHOT_PATH,
};

/// Packaged example config templates, keyed by the CLI `--example` value.
pub const EXAMPLE_FILE_MAP: &[(&str, &str)] = &[
    ("docker", "example.config.toml"),
    ("docker-zh", "example.config.zh.toml"),
    ("k8s", "example.config.k8s.toml"),
    ("k8s-zh", "example.config.k8s.zh.toml"),
];

/// Top-level CLI arguments.
#[derive(Debug, Parser)]
#[command(about = "Run the OpenSandbox server.")]
pub struct Cli {
    /// Path to the server config TOML file (overrides SANDBOX_CONFIG_PATH).
    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Enable auto-reload (development only).
    #[arg(long)]
    pub reload: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Generate a config file from packaged examples or the schema skeleton.
    #[command(name = "init-config")]
    InitConfig {
        /// Destination path for the config file (default: ~/.sandbox.toml).
        #[arg(default_value_os_t = default_config_path())]
        path: PathBuf,
        /// Packaged example to copy (docker, docker-zh, k8s, k8s-zh).
        #[arg(long)]
        example: Option<String>,
        /// Overwrite existing file when generating config.
        #[arg(long)]
        force: bool,
    },
    /// Copy snapshot records from a SQLite database to PostgreSQL.
    #[command(name = "migrate-snapshots")]
    MigrateSnapshots {
        /// Source SQLite database path.
        #[arg(long = "from", default_value_os_t = default_sqlite_snapshot_path())]
        sqlite_path: PathBuf,
        /// Target PostgreSQL connection string.
        #[arg(long = "to")]
        postgresql_dsn: String,
        /// Report what would be migrated without writing to PostgreSQL.
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
}

/// Default config path (`DEFAULT_CONFIG_PATH`).
pub fn default_config_path() -> PathBuf {
    resolve_config_path(None)
}

/// Default SQLite snapshot database path (`DEFAULT_SQLITE_SNAPSHOT_PATH`).
pub fn default_sqlite_snapshot_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    if DEFAULT_SQLITE_SNAPSHOT_PATH.starts_with("~/") {
        PathBuf::from(home).join(&DEFAULT_SQLITE_SNAPSHOT_PATH[2..])
    } else {
        PathBuf::from(DEFAULT_SQLITE_SNAPSHOT_PATH)
    }
}

/// Copy a packaged example config template to the target path
/// (`copy_example_config`).
pub fn copy_example_config(
    destination: Option<&Path>,
    force: bool,
    kind: &str,
) -> Result<PathBuf, String> {
    let filename = EXAMPLE_FILE_MAP
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, f)| *f)
        .ok_or_else(|| {
            let supported = EXAMPLE_FILE_MAP
                .iter()
                .map(|(k, _)| *k)
                .collect::<Vec<_>>()
                .join(", ");
            format!("Unsupported example kind '{kind}'. Choices: {supported}")
        })?;

    let dest_path = destination
        .map(Path::to_path_buf)
        .unwrap_or_else(default_config_path);
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if dest_path.exists() && !force {
        return Err(format!(
            "Config file already exists at {}. Use --force to overwrite.",
            dest_path.display()
        ));
    }

    // TODO(rust-rewrite): resolve packaged example resources. The Python build
    // ships them via `importlib.resources` under `opensandbox_server.examples`;
    // the Rust port reads them next to the executable / from `assets/`.
    let src = Path::new("opensandbox_server/examples").join(filename);
    if !src.is_file() {
        return Err(format!("Missing packaged example config template: {filename}"));
    }
    std::fs::copy(&src, &dest_path).map_err(|e| e.to_string())?;
    Ok(dest_path)
}

/// Render the full config skeleton with placeholder values
/// (`render_full_config`).
///
/// Python introspects the pydantic models to emit every field with its
/// description. The Rust port emits a static skeleton derived from `AppConfig`
/// so users must fill in explicit values.
pub fn render_full_config(destination: Option<&Path>, force: bool) -> Result<PathBuf, String> {
    let dest_path = destination
        .map(Path::to_path_buf)
        .unwrap_or_else(default_config_path);
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if dest_path.exists() && !force {
        return Err(format!(
            "Config file already exists at {}. Use --force to overwrite.",
            dest_path.display()
        ));
    }

    let content = r#"# Generated from OpenSandbox config schema. Remove sections you do not use.

[server]
# Bind address for the lifecycle API.
host = ""
# TCP port for the lifecycle API.
port = ""
# API key required on every lifecycle request.
api_key = ""
# Advertised endpoint IP used when building sandbox endpoints.
eip = ""
# Maximum sandbox TTL in seconds.
max_sandbox_timeout_seconds = ""
# Size of the blocking worker pool.
thread_pool_size = ""
# Uvicorn-equivalent keep-alive and graceful shutdown timeouts.
timeout_keep_alive = ""
timeout_graceful_shutdown = ""

[runtime]
# Container runtime backend: docker | kubernetes.
type = ""

[docker]
# Docker network mode used for sandboxes.
network_mode = ""
# Address sandbox ports are published on.
publish_host = ""
# execd port allocation range.
execd_port_start = ""
execd_port_end = ""
# Default sandbox image.
image = ""
# Allowed host paths for bind mounts.
host_path_allowlist = []

[egress]
# Egress rule rendering mode: dns | dns+nft.
mode = ""
# OTLP collector endpoint for egress telemetry.
otlp_endpoint = ""

[kubernetes]
# Namespace for sandbox workloads.
namespace = ""
# Kubeconfig path (ignored when in_cluster = true).
kubeconfig = ""
# Use in-cluster service account credentials.
in_cluster = ""
# Workload backend: batchsandbox | agent-sandbox.
workload_provider = ""
# Ingress mode: direct | gateway.
ingress_mode = ""

[store]
# Snapshot store backend: sqlite | postgresql.
backend = ""
# PostgreSQL DSN (required when backend = postgresql).
postgresql_dsn = ""
# Connection pool size.
pool_size = ""

[tenants]
# Tenant provider: file | http.
provider = ""
# Remote tenant service endpoint (provider = http).
endpoint = ""
# Maximum tolerated cache staleness in seconds.
max_stale_seconds = ""
# HTTP timeout in seconds.
timeout_seconds = ""
# Optional auth header/token for the remote tenant service.
auth_header = ""
auth_token = ""
# Local tenant config file (provider = file).
config_file = ""

[log]
# Log level.
level = ""
# Application log file path (rotating).
file_path = ""
# Access log file path (rotating).
access_file_path = ""
# Rotation size threshold in bytes.
max_bytes = ""
# Number of rotated files to retain.
backup_count = ""

[secure_access]
# Active HMAC key id.
active_key = ""
"#;

    std::fs::write(&dest_path, content).map_err(|e| e.to_string())?;
    Ok(dest_path)
}

/// Dispatch a parsed CLI invocation (`main`).
///
/// Returns `Ok(true)` when a subcommand handled the request (the caller should
/// exit), and `Ok(false)` when the server should start.
pub fn dispatch(cli: &Cli) -> Result<bool, String> {
    match &cli.command {
        Some(Command::InitConfig {
            path,
            example,
            force,
        }) => {
            match example {
                Some(kind) => {
                    let dest = copy_example_config(Some(path), *force, kind)?;
                    println!("Wrote example config ({kind}) to {}\n", dest.display());
                }
                None => {
                    let dest = render_full_config(Some(path), *force)?;
                    println!("Wrote full config skeleton to {}\n", dest.display());
                }
            }
            Ok(true)
        }
        Some(Command::MigrateSnapshots {
            sqlite_path,
            postgresql_dsn,
            dry_run,
        }) => {
            let result = migrate_sqlite_snapshots_to_postgresql(
                sqlite_path,
                postgresql_dsn,
                *dry_run,
            )?;
            let mode = if result.dry_run { "dry-run" } else { "migrated" };
            println!(
                "Snapshots {mode}: total={}, migrated={}, skipped={}\n",
                result.total, result.migrated, result.skipped
            );
            Ok(true)
        }
        None => {
            if let Some(config) = &cli.config {
                std::env::set_var(CONFIG_ENV_VAR, config);
            }
            Ok(false)
        }
    }
}
