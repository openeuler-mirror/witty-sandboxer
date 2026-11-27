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
    #[arg(long = "resume-timeout")]
    pub resume_timeout: Option<String>,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

#[derive(Debug, Args)]
pub struct RenewArgs {
    pub sandbox_id: String,
    #[arg(short = 't', long)]
    pub timeout: String,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

#[derive(Debug, Args)]
pub struct EndpointArgs {
    pub sandbox_id: String,
    #[arg(short = 'p', long)]
    pub port: u16,
    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,
}

/// Dispatch `sandbox` subcommands.
pub fn run(ctx: &ClientContext, command: SandboxCommand) -> Result<(), String> {
    match command {
        SandboxCommand::Create(args) => create(ctx, args),
        SandboxCommand::List(args) => list(ctx, args),
        SandboxCommand::Get(args) => get(ctx, args),
        SandboxCommand::Kill(args) => kill(ctx, args),
        SandboxCommand::Pause(args) => pause(ctx, args),
        SandboxCommand::Resume(args) => resume(ctx, args),
        SandboxCommand::Renew(args) => renew(ctx, args),
        SandboxCommand::Endpoint(args) => endpoint(ctx, args),
        SandboxCommand::Health(args) => health(ctx, args),
        SandboxCommand::Metrics(args) => metrics(ctx, args),
    }
}

fn sdk_err(err: sandbox_sdk::exceptions::SandboxException) -> String {
    err.to_string()
}

fn create(ctx: &ClientContext, args: CreateArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    if args.image.is_some() == args.snapshot.is_some() {
        return Err("Exactly one of --image or --snapshot must be specified".into());
    }
    let image = match args.snapshot.clone() {
        Some(_) => None,
        None => Some(SandboxImageSpec::new(resolve_image(
            ctx,
            args.image.as_deref(),
        )?)),
    };
    let timeout = match args.timeout.as_deref() {
        Some(value) => crate::utils::parse_nullable_duration(value)?,
        None => ctx
            .resolved_config
            .default_timeout
            .as_deref()
            .map(crate::utils::parse_nullable_duration)
            .transpose()?
            .unwrap_or(Some(Duration::from_secs(600))),
    };
    let ready_timeout = match args.ready_timeout.as_deref() {
        Some(value) => parse_duration(value)?,
        None => DEFAULT_READY_TIMEOUT,
    };

    let options = sandbox_sdk::sandbox::SandboxCreateOptions {
        image,
        snapshot_id: args.snapshot,
        timeout,
        ready_timeout,
        env: Some(parse_key_values(&args.envs)?),
        metadata: Some(parse_key_values(&args.metadata)?),
        resource: Some(parse_key_values(&args.resources)?),
        extensions: Some(parse_key_values(&args.extensions)?),
        skip_health_check: args.skip_health_check,
        ..Default::default()
    };

    let sandbox = ctx
        .manager()
        .map_err(|e| sdk_err(e))?
        .create(options)
        .map_err(sdk_err)?;
    let payload = serde_json::json!({
        "sandbox_id": sandbox.sandbox_id(),
        "status": "created",
    });
    ctx.output.print_dict(&payload);
    Ok(())
}

fn list(ctx: &ClientContext, args: ListArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let filter = SandboxFilter {
        states: if args.states.is_empty() {
            None
        } else {
            Some(args.states)
        },
        metadata: if args.metadata.is_empty() {
            None
        } else {
            Some(parse_key_values(&args.metadata)?)
        },
        page: args.page,
        page_size: args.page_size,
    };
    let paged = ctx
        .manager()
        .map_err(sdk_err)?
        .list_sandbox_infos(filter)
        .map_err(sdk_err)?;
    let rows = paged
        .sandbox_infos
        .iter()
        .map(to_json)
        .collect::<Vec<_>>();
    ctx.output
        .print_rows(&rows, &["id", "status", "created_at", "expires_at"]);
    Ok(())
}

fn get(ctx: &ClientContext, args: GetArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    let info = ctx
        .manager()
        .map_err(sdk_err)?
        .get_sandbox_info(&id)
        .map_err(sdk_err)?;
    ctx.output.print_dict(&to_json(&info));
    Ok(())
}

fn kill(ctx: &ClientContext, args: KillArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let manager = ctx.manager().map_err(sdk_err)?;
    for sandbox_id in &args.sandbox_ids {
        let id = ctx.resolve_sandbox_id(sandbox_id);
        manager.kill_sandbox(&id).map_err(sdk_err)?;
        ctx.output.success(&format!("Killed sandbox {id}"));
    }
    Ok(())
}

fn pause(ctx: &ClientContext, args: GetArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    ctx.manager()
        .map_err(sdk_err)?
        .pause_sandbox(&id)
        .map_err(sdk_err)?;
    ctx.output.success(&format!("Paused sandbox {id}"));
    Ok(())
}

fn resume(ctx: &ClientContext, args: ResumeArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    let timeout = match args.resume_timeout.as_deref() {
        Some(value) => parse_duration(value)?,
        None => DEFAULT_READY_TIMEOUT,
    };
    sandbox_sdk::sync::sandbox::SandboxSync::resume(
        &id,
        Some(ctx.connection_config()),
        timeout,
        Duration::from_millis(200),
        args.skip_health_check,
    )
    .map_err(sdk_err)?;
    ctx.output.success(&format!("Resumed sandbox {id}"));
    Ok(())
}

fn renew(ctx: &ClientContext, args: RenewArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    let timeout = parse_duration(&args.timeout)?;
    let response = ctx
        .manager()
        .map_err(sdk_err)?
        .renew_sandbox(&id, timeout)
        .map_err(sdk_err)?;
    ctx.output.print_dict(&serde_json::json!({
        "sandbox_id": id,
        "expires_at": response.expires_at.to_rfc3339(),
    }));
    Ok(())
}

fn endpoint(ctx: &ClientContext, args: EndpointArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    let sandbox = sandbox_sdk::sync::sandbox::SandboxSync::connect(
        &id,
        Some(ctx.connection_config()),
        DEFAULT_READY_TIMEOUT,
        Duration::from_millis(200),
        true,
    )
    .map_err(sdk_err)?;
    let endpoint = sandbox.get_endpoint(args.port).map_err(sdk_err)?;
    ctx.output.print_dict(&to_json(&endpoint));
    Ok(())
}

fn health(ctx: &ClientContext, args: GetArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    let sandbox = sandbox_sdk::sync::sandbox::SandboxSync::connect(
        &id,
        Some(ctx.connection_config()),
        DEFAULT_READY_TIMEOUT,
        Duration::from_millis(200),
        true,
    )
    .map_err(sdk_err)?;
    let healthy = sandbox.is_healthy();
    ctx.output.print_dict(&serde_json::json!({
        "sandbox_id": id,
        "healthy": healthy,
    }));
    Ok(())
}

fn metrics(ctx: &ClientContext, args: GetArgs) -> Result<(), String> {
    ensure_output_format(args.output.as_deref(), &["table", "json"])?;
    let id = ctx.resolve_sandbox_id(&args.sandbox_id);
    let sandbox = sandbox_sdk::sync::sandbox::SandboxSync::connect(
        &id,
        Some(ctx.connection_config()),
        DEFAULT_READY_TIMEOUT,
        Duration::from_millis(200),
        true,
    )
    .map_err(sdk_err)?;
    let metrics = sandbox.get_metrics().map_err(sdk_err)?;
    ctx.output
        .print_dict(&serde_json::to_value(&metrics).unwrap_or_default());
    Ok(())
}
