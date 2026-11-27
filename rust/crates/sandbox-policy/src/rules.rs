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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subcommands: Option<Vec<String>>,
    /// 位置参数在此列表中（含子路径）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_in: Option<Vec<String>>,
    /// 参数含这些子串（OR 逻辑，带空格模式为 AND）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args_contain: Option<Vec<String>>,
    /// 条件安全：命中即不视为 safe 的精确参数。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deny_args: Option<Vec<String>>,
    /// 条件安全：命中即不视为 safe 的参数前缀。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deny_arg_prefixes: Option<Vec<String>>,
    /// 命中原因（人类可读）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// 额外授权（permissions 段专用）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<Grant>,
}

/// 额外授权（`grant` 字段）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    /// 授予网络权限（只能为 true）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<bool>,
    /// 授予额外可写路径。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_paths: Option<Vec<String>>,
}

/// 全量规则表（内置 + 用户扩展合并后）。
#[derive(Debug, Clone)]
pub struct RuleTables {
    /// 毁灭性命令 - 直接 DENY。
