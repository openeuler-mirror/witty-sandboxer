//! Port of `opensandbox_cli/commands/skills.py`.
//!
//! Rust skeleton: the Python module is mapped one-to-one, but the
//! translation is tracked as a follow-up PR. Symbols below are the
//! authoritative inventory from the Python source.
//!
//! - `class CopyScopeConfig`
//! - `class AppendScopeConfig`
//! - `class TargetConfig`
//! - `class InstallResult`
//! - `class UninstallResult`
//!
//! Functions: `_marker_begin`, `_marker_end`, `_get_scope_cfg`, `_target_layout_summary`, `_target_destination`, `_render_for_target`, `_get_output_formatter`, `_prepare_skills_output`, `_emit_output`, `_remove_marked_block`, `_is_installed`, `_build_marked_block`, `_install_copy`, `_install_append`, `_install_target`, `_uninstall_target`, `_resolve_skills`, `_install_guidance_text`, `skills_group`, `skills_install`, `skills_show`, `skills_list`, `skills_uninstall`

// TODO(rust-rewrite): translate the symbols listed above.

/// Placeholder for Python `CopyScopeConfig`.
pub struct CopyScopeConfig;

/// Placeholder guard: signals this module has unmigrated functions.
pub const PENDING_PORT: bool = true;
