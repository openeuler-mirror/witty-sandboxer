//! linux-sandbox FileSystemSandboxPolicy JSON 构建（Python `_special_entry` /
//! `_absolute_path_entry` / `_READ_ONLY_ENTRIES` / `_WORKSPACE_WRITE_ENTRIES` /
//! `_build_filesystem_policy` / `_build_network_policy`）。

use serde_json::{json, Value};

use crate::classify::AdditionalPermissions;

/// 构建 Special 类型的 FileSystemSandboxEntry。
pub fn special_entry(kind: &str, access: &str) -> Value {
    json!({
        "path": {"type": "special", "value": {"kind": kind}},
        "access": access,
    })
}

/// 构建绝对路径类型的 FileSystemSandboxEntry。
pub fn absolute_path_entry(path: &str, access: &str) -> Value {
    json!({
        "path": {"type": "path", "path": path},
        "access": access,
    })
}

/// 只读模板：根目录只读（禁网）。
pub fn read_only_entries() -> Vec<Value> {
    vec![special_entry("root", "read")]
}

/// 工作区可写模板：根目录只读 + cwd / /tmp 可写。
pub fn workspace_write_entries() -> Vec<Value> {
    vec![
        special_entry("root", "read"),
        special_entry("current_working_directory", "write"),
        special_entry("slash_tmp", "write"),
    ]
}

/// 根据分类和额外权限构建 FileSystemSandboxPolicy JSON。
///
/// 仅 default 分类允许合并额外权限。
pub fn build_filesystem_policy(
    decision: &str,
    additional_permissions: &Option<AdditionalPermissions>,
) -> Value {
    let mut entries = if decision == "safe" {
        read_only_entries()
    } else {
        workspace_write_entries()
    };

    if decision == "default" {
        if let Some(perms) = additional_permissions {
            if let Some(filesystem) = &perms.file_system {
                for write_path in &filesystem.write {
                    entries.push(absolute_path_entry(write_path, "write"));
                }
                for read_path in &filesystem.read {
                    entries.push(absolute_path_entry(read_path, "read"));
                }
            }
        }
    }

    json!({"kind": "restricted", "entries": entries})
}

/// 根据分类和额外权限确定 NetworkSandboxPolicy。
///
/// 仅 default 分类且显式授权网络时才放开。
pub fn build_network_policy(
    decision: &str,
    additional_permissions: &Option<AdditionalPermissions>,
) -> String {
    if decision == "default" {
        if let Some(perms) = additional_permissions {
            if let Some(network) = &perms.network {
                if network.enabled {
                    return "enabled".to_string();
                }
            }
        }
    }
    "restricted".to_string()
}
