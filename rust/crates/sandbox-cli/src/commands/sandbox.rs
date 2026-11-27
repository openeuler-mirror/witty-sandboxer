//! `sandbox` command group (`commands/sandbox.py`).
//!
//! Thin wrappers over `SandboxManagerSync` and `SandboxSync`; all rendering is
//! delegated to `OutputFormatter`.

use std::time::Duration;

use clap::{Args, Subcommand};
use sandbox_sdk::models::sandboxes::{SandboxFilter, SandboxImageSpec};

use crate::client::ClientContext;
use crate::utils::{parse_duration, parse_key_values};

/// Default readiness timeout used when the caller omits one.
pub const DEFAULT_READY_TIMEOUT: Duration = Duration::from_secs(30);

/// Reject output formats a command cannot render (`ensure_output_format`).
fn ensure_output_format(requested: Option<&str>, allowed: &[&str]) -> Result<(), String> {
    match requested {
        Some(fmt) => {
            let fmt = fmt.to_lowercase();
            if allowed.contains(&fmt.as_str()) {
                Ok(())
            } else {
                Err(format!(
                    "This command does not support `-o {fmt}`. Allowed values: {}.",
                    allowed.join(", ")
                ))
            }
        }
        None => Ok(()),
    }
}

/// Resolve the sandbox image from the flag or config default.
fn resolve_image(ctx: &ClientContext, provided: Option<&str>) -> Result<String, String> {
    provided
        .map(str::to_string)
        .or_else(|| ctx.resolved_config.default_image.clone())
        .ok_or_else(|| "Missing --image (no defaults.image configured)".to_string())
}

#[derive(Debug, Subcommand)]
pub enum SandboxCommand {
    /// Create a sandbox.
    Create(CreateArgs),
    /// List sandboxes.
    List(ListArgs),
    /// Show a sandbox.
    Get(GetArgs),
    /// Kill one or more sandboxes.
    Kill(KillArgs),
    /// Pause a sandbox.
    Pause(GetArgs),
    /// Resume a paused sandbox.
    Resume(ResumeArgs),
    /// Renew a sandbox expiration.
    Renew(RenewArgs),
    /// Show a sandbox endpoint.
    Endpoint(EndpointArgs),
    /// Check sandbox health.
    Health(GetArgs),
    /// Show sandbox metrics.
    Metrics(GetArgs),
}

#[derive(Debug, Args)]
pub struct CreateArgs {
    #[arg(short = 'i', long)]
    pub image: Option<String>,
    #[arg(long)]
    pub snapshot: Option<String>,
    #[arg(short = 't', long)]
    pub timeout: Option<String>,
    #[arg(short = 'e', long = "env")]
    pub envs: Vec<String>,
    #[arg(short = 'm', long = "metadata")]
    pub metadata: Vec<String>,
    #[arg(long = "extension")]
    pub extensions: Vec<String>,
    #[arg(long = "resource")]
    pub resources: Vec<String>,
    #[arg(long = "ready-timeout")]
    pub ready_timeout: Option<String>,
    #[arg(long = "skip-health-check", default_value_t = false)]
    pub skip_health_check: bool,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

#[derive(Debug, Args)]
pub struct ListArgs {
    #[arg(short = 's', long = "state")]
    pub states: Vec<String>,
    #[arg(short = 'm', long = "metadata")]
    pub metadata: Vec<String>,
    #[arg(long)]
    pub page: Option<i64>,
    #[arg(long = "page-size")]
    pub page_size: Option<i64>,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

#[derive(Debug, Args)]
pub struct GetArgs {
    pub sandbox_id: String,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

#[derive(Debug, Args)]
pub struct KillArgs {
    #[arg(required = true)]
    pub sandbox_ids: Vec<String>,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

#[derive(Debug, Args)]
pub struct ResumeArgs {
    pub sandbox_id: String,
    #[arg(long = "skip-health-check", default_value_t = false)]
    pub skip_health_check: bool,
