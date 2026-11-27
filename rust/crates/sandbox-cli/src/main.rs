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
    /// Disable colored output.
    #[arg(long)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Manage sandboxes.
    Sandbox {
        #[command(subcommand)]
        command: commands::sandbox::SandboxCommand,
    },
    /// Manage the CLI configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Run commands inside a sandbox.
    Command(StubArgs),
    /// Manage sandbox files.
    File(StubArgs),
    /// Manage sandbox egress rules.
    Egress(StubArgs),
    /// Manage the sandbox credential vault.
    CredentialVault(StubArgs),
    /// Collect sandbox diagnostics.
    Diagnostics(StubArgs),
    /// Developer/operations endpoints.
    Devops(StubArgs),
    /// List or install bundled agent skills.
    Skills(StubArgs),
}

/// Arguments for groups whose translation is still pending.
#[derive(Debug, clap::Args)]
pub struct StubArgs {
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Create a default CLI config file.
    Init {
        #[arg(long)]
        force: bool,
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Show the resolved configuration.
    Show,
    /// Print the effective config file path.
    Path,
}

fn main() {
    let cli = Cli::parse();

    let overrides = CliOverrides {
        api_key: cli.api_key.clone(),
        domain: cli.domain.clone(),
        protocol: cli.protocol.clone(),
        request_timeout: cli.request_timeout,
        use_server_proxy: if cli.use_server_proxy {
            Some(true)
        } else {
            None
        },
        config_path: cli.config.clone(),
    };
    let mut resolved = resolve_config(&overrides);
    if cli.no_color {
        resolved.color = false;
    }

    let config_path = cli.config.clone().unwrap_or_else(default_config_path);
    let ctx = ClientContext::new(resolved, config_path);

    let result = match cli.command {
        None => {
            println!("opensandbox {VERSION}");
            Ok(())
        }
        Some(Command::Sandbox { command }) => commands::sandbox::run(&ctx, command),
        Some(Command::Config { command }) => run_config(&ctx, command),
        Some(Command::Command(_))
        | Some(Command::File(_))
        | Some(Command::Egress(_))
        | Some(Command::CredentialVault(_))
        | Some(Command::Diagnostics(_))
        | Some(Command::Devops(_))
        | Some(Command::Skills(_)) => Err(
            "this command group is not implemented in the Rust port yet \
             (see crates/sandbox-cli/src/commands)"
                .to_string(),
        ),
    };

    if let Err(err) = result {
        ctx.output.error_panel(&err, "Error");
        ctx.close();
        std::process::exit(1);
    }
