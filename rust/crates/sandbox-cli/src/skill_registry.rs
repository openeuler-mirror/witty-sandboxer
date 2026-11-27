//! Built-in skill metadata and rendering helpers (`skill_registry.py`).

use std::path::{Path, PathBuf};

/// A bundled skill shipped with the CLI (`SkillSpec`).
#[derive(Debug, Clone, Copy)]
pub struct SkillSpec {
    pub slug: &'static str,
    pub package_file: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub trigger_hint: &'static str,
    pub marker_id: &'static str,
}

/// Bundled skills in stable declaration order (`BUILTIN_SKILLS`).
pub const BUILTIN_SKILLS: &[SkillSpec] = &[
    SkillSpec {
        slug: "sandbox-troubleshooting",
        package_file: "opensandbox-sandbox-troubleshooting.md",
        title: "OpenSandbox Sandbox Troubleshooting",
        summary: "Triage failed or unhealthy sandboxes with state, health, stable \
                  diagnostic logs/events, and concrete remediation steps.",
        trigger_hint: "Use when the user reports sandbox startup failures, crashes, OOM, \
                       image pull problems, pending sandboxes, or unreachable services.",
        marker_id: "opensandbox-sandbox-troubleshooting",
    },
    SkillSpec {
        slug: "sandbox-lifecycle",
        package_file: "opensandbox-sandbox-lifecycle.md",
        title: "OpenSandbox Sandbox Lifecycle",
        summary: "Create, inspect, renew, pause, resume, and terminate sandboxes \
                  with the right defaults and follow-up checks.",
        trigger_hint: "Use when the user wants to create or manage a sandbox and needs \
                       the exact OpenSandbox CLI/API flow.",
        marker_id: "opensandbox-sandbox-lifecycle",
    },
    SkillSpec {
        slug: "command-execution",
        package_file: "opensandbox-command-execution.md",
        title: "OpenSandbox Command Execution",
        summary: "Run foreground and background commands, inspect status/logs, and \
                  use persistent sessions inside a sandbox.",
        trigger_hint: "Use when the user wants to execute commands in a sandbox, collect \
