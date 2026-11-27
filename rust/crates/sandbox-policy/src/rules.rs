//! sandbox-policy 安全规则配置（Python `rules.py` 的 Rust 重写）。
//!
//! 用户扩展写在同目录 `rules.yaml`。command、command_prefix、pattern 或安全命令名
//! 只要已在内置表出现，yaml 里的同名条目会被忽略，以内置定义为准。

mod builtin;
mod user_rules;

use std::collections::HashSet;

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

/// 一条分类/授权规则（对应 Python 的规则 dict）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// 精确匹配可执行文件名（主键之一）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// 前缀匹配（mkfs.ext4 等，主键之一）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command_prefix: Option<String>,
    /// 全命令字面子串匹配（主键之一）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// OS 限制（如 "linux"）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    /// sudo 等递归检查子命令。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
    /// 第一个参数须在列表中。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_arg_in: Option<Vec<String>>,
    /// 含这些 flag 才命中（OR 逻辑）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<Vec<String>>,
    /// 子命令匹配（第一个非 flag 参数）。
