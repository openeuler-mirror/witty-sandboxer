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
                       logs, interrupt work, or reuse a persistent shell session.",
        marker_id: "opensandbox-command-execution",
    },
    SkillSpec {
        slug: "file-operations",
        package_file: "opensandbox-file-operations.md",
        title: "OpenSandbox File Operations",
        summary: "Read, write, upload, download, search, replace, and manage files \
                  inside a sandbox without hand-wavy shell advice.",
        trigger_hint: "Use when the user needs file or directory manipulation inside an \
                       OpenSandbox sandbox.",
        marker_id: "opensandbox-file-operations",
    },
    SkillSpec {
        slug: "network-egress",
        package_file: "opensandbox-network-egress.md",
        title: "OpenSandbox Network Egress",
        summary: "Inspect and patch sandbox runtime egress rules when the user \
                  needs to allow or deny outbound domains.",
        trigger_hint: "Use when the user needs to view or modify outbound network access \
                       for a sandbox, or debug domain allow and deny behavior.",
        marker_id: "opensandbox-network-egress",
    },
    SkillSpec {
        slug: "credential-vault",
        package_file: "opensandbox-credential-vault.md",
        title: "OpenSandbox Credential Vault",
        summary: "Create, inspect, patch, and delete sandbox-local Credential Vault \
                  state without exposing plaintext secrets in shell flags.",
        trigger_hint: "Use when the user needs outbound credential injection for tools \
                       inside a sandbox, or wants to manage Credential Vault credentials \
                       and bindings at runtime.",
        marker_id: "opensandbox-credential-vault",
    },
];

/// Default skill (`DEFAULT_SKILL`).
pub const DEFAULT_SKILL: &str = "sandbox-troubleshooting";

/// All bundled skills in declaration order (`list_builtin_skills`).
pub fn list_builtin_skills() -> &'static [SkillSpec] {
    BUILTIN_SKILLS
}

/// Look up a bundled skill by slug (`get_builtin_skill`).
pub fn get_builtin_skill(slug: &str) -> Option<&'static SkillSpec> {
    BUILTIN_SKILLS.iter().find(|skill| skill.slug == slug)
}

/// Locate the bundled skill file (`get_builtin_skill_source`).
pub fn get_builtin_skill_source(skill: &SkillSpec) -> PathBuf {
    Path::new("skills").join(skill.package_file)
}

/// Load bundled skill markdown (`read_skill_markdown`).
pub fn read_skill_markdown(skill: &SkillSpec) -> Result<String, String> {
    let path = get_builtin_skill_source(skill);
    std::fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))
}

/// Split markdown into YAML frontmatter and body (`split_frontmatter`).
pub fn split_frontmatter(markdown: &str) -> (Option<&str>, &str) {
    if !markdown.starts_with("---\n") {
        return (None, markdown);
    }
    match markdown[4..].find("\n---\n") {
        Some(offset) => {
            let closing = 4 + offset;
            (Some(&markdown[4..closing]), &markdown[closing + 5..])
        }
        None => (None, markdown),
    }
}

/// Extract a markdown section by exact heading text (`extract_section`).
pub fn extract_section(body: &str, heading: &str) -> Option<String> {
    let mut capture = false;
    let mut capture_level = 0usize;
    let mut captured: Vec<&str> = Vec::new();

    for line in body.lines() {
        if line.starts_with("## ") || line.starts_with("### ") {
            if capture {
                if capture_level == 2 && line.starts_with("## ") {
                    break;
                }
                if capture_level == 3 && (line.starts_with("## ") || line.starts_with("### ")) {
                    break;
                }
            }
            if line == format!("## {heading}") {
                capture = true;
                capture_level = 2;
                continue;
            }
            if line == format!("### {heading}") {
                capture = true;
                capture_level = 3;
                continue;
            }
        }
        if capture {
            captured.push(line);
        }
    }

    let joined = captured.join("\n").trim().to_string();
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

/// Render skill content for the target tool (`render_skill_for_target`).
pub fn render_skill_for_target(
    skill: &SkillSpec,
    markdown: &str,
    preserve_frontmatter: bool,
) -> String {
    let (frontmatter, body) = split_frontmatter(markdown);
    let body = body.trim();

    if preserve_frontmatter || frontmatter.is_none() {
        return format!("{}\n", markdown.trim());
    }

    format!("# {}\n\n{}\n\n{}\n", skill.title, skill.summary, body)
}
