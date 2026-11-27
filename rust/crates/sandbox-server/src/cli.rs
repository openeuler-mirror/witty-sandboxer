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

