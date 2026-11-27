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
