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

