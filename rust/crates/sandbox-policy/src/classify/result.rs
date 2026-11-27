//! 分类结果结构与打包工具（Python `_pack` / `_parse_command` 等）。

use std::path::Path;

use serde::{Deserialize, Serialize};

/// 额外权限（`additional_permissions` 字段，由 grant 转换而来）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdditionalPermissions {
    /// 网络授权。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<NetworkPermission>,
    /// 文件系统授权。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_system: Option<FileSystemPermission>,
}

/// 网络授权（当前只有 enabled 一种形态）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkPermission {
    pub enabled: bool,
}

/// 文件系统授权（额外读写路径）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FileSystemPermission {
    /// 额外可写路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub write: Vec<String>,
    /// 额外可读路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read: Vec<String>,
}

/// 四层分类结果（对应 Python `classify()` 返回的 dict）。
#[derive(Debug, Clone, Serialize)]
pub struct Classification {
    /// destructive / dangerous / safe / default。
    pub decision: String,
    /// 命中原因。
    pub reason: String,
    /// 原始命令。
    pub command: String,
    /// 额外权限（仅 default 分类可能非空；None 序列化为 null）。
    pub additional_permissions: Option<AdditionalPermissions>,
}

/// 打包分类结果（对应 `_pack`）。
pub fn pack(
    decision: &str,
    reason: impl Into<String>,
    command: &str,
    additional_permissions: Option<AdditionalPermissions>,
) -> Classification {
    Classification {
        decision: decision.to_string(),
        reason: reason.into(),
        command: command.to_string(),
        additional_permissions,
    }
}

/// shlex 拆分命令；解析失败时退化为按空白拆分（对应 `_parse_command`）。
pub fn parse_command(command: &str) -> Vec<String> {
    match shell_words::split(command) {
        Ok(parts) => parts,
        Err(_) => command.split_whitespace().map(str::to_string).collect(),
    }
}

/// 取可执行文件名（对应 `PurePath(parts[0]).name`）。
pub fn path_name(s: &str) -> String {
    Path::new(s)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
