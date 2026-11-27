//! `opensandbox` CLI entry point (`main.py` / `__main__.py`).
//!
//! Python registers nine Click command groups on a root group with global
//! connection options. The Rust port mirrors that surface with clap. The
//! `sandbox` and `config` groups are fully wired to the SDK; the remaining
//! groups are registered but not translated yet (see their modules).

mod __main__;
mod client;
mod commands;
mod config;
mod output;
mod skill_registry;
mod utils;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

use client::ClientContext;
use config::{default_config_path, init_config_file, resolve_config, CliOverrides};

/// Deployed CLI package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Parser)]
#[command(
    name = "opensandbox",
    version = VERSION,
    about = "OpenSandbox CLI — manage sandboxes from your terminal.",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// API key for authentication.
    #[arg(long, env = "OPEN_SANDBOX_API_KEY")]
    pub api_key: Option<String>,
    /// API server domain (e.g. localhost:8080).
    #[arg(long, env = "OPEN_SANDBOX_DOMAIN")]
    pub domain: Option<String>,
    /// Protocol (http/https).
    #[arg(long, value_parser = ["http", "https"])]
    pub protocol: Option<String>,
    /// Request timeout in seconds.
    #[arg(long)]
    pub request_timeout: Option<i64>,
    /// Route execd and endpoint traffic through the sandbox server proxy.
    #[arg(long)]
    pub use_server_proxy: bool,
    /// Config file path.
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Enable verbose/debug output.
    #[arg(short, long)]
    pub verbose: bool,
