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
