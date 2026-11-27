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
    pub destructive_rules: Vec<Rule>,
    /// 危险命令 - 沙箱执行，禁止自动补权限。
    pub dangerous_rules: Vec<Rule>,
    /// 无条件只读命令。
    pub safe_commands: HashSet<String>,
    /// 仅 Linux 的无条件只读命令。
    pub safe_commands_linux: HashSet<String>,
    /// 条件安全命令（deny_args / deny_arg_prefixes）。
    pub safe_conditional: Vec<Rule>,
    /// 脚本里出现这些符号时，不做 bash -c 安全拆分。
    pub shell_unsafe_operators: Vec<String>,
    /// 允许出现在安全链式命令中的分隔符。
    pub shell_safe_operators: Vec<String>,
    /// default 命令可自动补的网络或写路径。
    pub permission_rules: Vec<Rule>,
}

impl RuleTables {
    /// 内置表 + 用户扩展（对应 Python 模块导入时的顶层执行逻辑）。
    fn load() -> Self {
        let mut tables = RuleTables {
            destructive_rules: builtin::destructive_rules(),
            dangerous_rules: builtin::dangerous_rules(),
            safe_commands: builtin::safe_commands(),
            safe_commands_linux: builtin::safe_commands_linux(),
            safe_conditional: builtin::safe_conditional(),
            shell_unsafe_operators: builtin::shell_unsafe_operators(),
            shell_safe_operators: builtin::shell_safe_operators(),
            permission_rules: builtin::permission_rules(),
        };
        user_rules::apply_user_rules(&mut tables);
        tables
    }
}

/// 进程级单例：首次访问时加载内置规则并合并 `rules.yaml`。
pub static RULE_TABLES: Lazy<RuleTables> = Lazy::new(RuleTables::load);
