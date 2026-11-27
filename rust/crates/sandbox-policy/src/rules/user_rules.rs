//! 用户扩展规则（Python `rules.py` 的 `_reserve_builtin` / `_clean_rule` /
//! `_apply_user_rules` 系列）。
//!
//! Python 在模块导入时读取 `rules.yaml`；Rust 版在 `RULE_TABLES` 首次初始化时
//! 解析编译期嵌入的同名文件（内容与 Python 仓库保持一致）。

use std::collections::HashSet;

use serde_yaml::Value;

use super::{Grant, Rule, RuleTables};

/// 与 Python 仓库同步的默认 `rules.yaml`（示例全部被注释，实际为空配置）。
const USER_RULES_YAML: &str = include_str!("../rules.yaml");

/// 规则允许的全部字段。
const RULE_FIELDS: &[&str] = &[
    "command",
    "command_prefix",
    "pattern",
    "os",
    "recursive",
    "first_arg_in",
    "flags",
    "subcommands",
    "target_in",
    "args_contain",
    "deny_args",
    "deny_arg_prefixes",
    "reason",
    "grant",
];

/// 值为字符串列表的字段。
const LIST_FIELDS: &[&str] = &[
    "first_arg_in",
    "flags",
    "subcommands",
    "target_in",
    "args_contain",
    "deny_args",
    "deny_arg_prefixes",
];

/// 分类规则段（段名, 主键要求）。`"command"` 表示只能用 command 做主键。
const CLASSIFY_SECTIONS: &[(&str, &str)] = &[
    ("destructive", "any"),
    ("dangerous", "any"),
    ("safe_conditional", "command"),
];

fn warn(message: &str) {
    eprintln!("rules.yaml: {message}");
}

/// 内置主键登记表，供冲突判断使用。
struct Reserved {
    names: HashSet<String>,
    prefixes: HashSet<String>,
    patterns: HashSet<String>,
    operators: HashSet<String>,
}

impl Reserved {
    /// 把内置规则的主键登记下来（对应 `_reserve_builtin`）。
    fn from_tables(tables: &RuleTables) -> Self {
        let mut reserved = Reserved {
            names: HashSet::new(),
            prefixes: HashSet::new(),
            patterns: HashSet::new(),
            operators: HashSet::new(),
        };
        let builtin_rules = tables
            .destructive_rules
            .iter()
            .chain(tables.dangerous_rules.iter())
            .chain(tables.safe_conditional.iter())
            .chain(tables.permission_rules.iter());
        for rule in builtin_rules {
            if let Some(command) = &rule.command {
                reserved.names.insert(command.clone());
            }
            if let Some(prefix) = &rule.command_prefix {
                reserved.prefixes.insert(prefix.clone());
            }
            if let Some(pattern) = &rule.pattern {
                reserved.patterns.insert(pattern.clone());
            }
        }
        reserved.names.extend(tables.safe_commands.iter().cloned());
        reserved
            .names
            .extend(tables.safe_commands_linux.iter().cloned());
        reserved
            .operators
            .extend(tables.shell_unsafe_operators.iter().cloned());
        reserved
            .operators
            .extend(tables.shell_safe_operators.iter().cloned());
        reserved
    }

    /// 命令名与内置 command / command_prefix 重叠则视为冲突。
    fn name_conflicts(&self, name: &str) -> bool {
        if self.names.contains(name) || self.prefixes.contains(name) {
            return true;
        }
        self.prefixes.iter().any(|prefix| name.starts_with(prefix))
    }

    /// 前缀会命中已有命令或前缀时视为冲突，避免放宽内置分类。
    fn prefix_conflicts(&self, prefix: &str) -> bool {
        if self.name_conflicts(prefix) {
            return true;
        }
        if self
            .prefixes
            .iter()
            .any(|owned| prefix.starts_with(owned) || owned.starts_with(prefix))
        {
