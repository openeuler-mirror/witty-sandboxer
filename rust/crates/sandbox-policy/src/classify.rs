//! 命令安全分类器 - 四层分类 + 统一规则引擎（Python `classify.py` 的 Rust 重写）。
//!
//! 分类层级（优先级从高到低）：
//! 1. destructive → 直接拒绝，不进沙箱
//! 2. dangerous   → 沙箱执行，禁止自动补权限
//! 3. safe        → 沙箱执行，无需补权限
//! 4. default     → 沙箱执行，可自动补最小权限
//!
//! 注：分类直接决定沙箱策略（safe→只读，dangerous/default→workspace-write），
//! 分类层同时控制是否允许扩权。
//!
//! 规则来自同包 rules 模块，用户扩展写在 rules.yaml（与内置规则冲突时以内置
//! 规则为准）。命令行入口是 `sandbox-policy classify`。

mod chain;
mod engine;
mod permissions;
mod result;
mod safe;
mod shell_wrapper;
mod sudo;

use result::{path_name, Classification};
use shell_wrapper::check_with_shell_wrapper;
use sudo::strip_sudo_options;

use crate::rules::{Rule, RuleTables, RULE_TABLES};

pub use result::{
    pack, parse_command, AdditionalPermissions, FileSystemPermission, NetworkPermission,
};

/// 命令分类器（对应 Python `CommandClassifier`）。
#[derive(Debug, Default, Clone)]
pub struct CommandClassifier {
    /// 规则表（进程级单例）。
    pub tables: &'static RuleTables,
}

impl CommandClassifier {
    pub fn new() -> Self {
        Self {
            tables: &RULE_TABLES,
        }
    }

    // --- 四层检测 ---

    /// 检查是否为毁灭性命令（含 sudo 递归）。
    fn is_destructive(&self, parts: &[String], full_cmd: &str) -> (bool, String) {
        if !parts.is_empty() && path_name(&parts[0]) == "sudo" && parts.len() > 1 {
            let inner = strip_sudo_options(parts);
            if !inner.is_empty() {
                let inner_full = inner.join(" ");
                let (ok, reason) = self.is_destructive(inner, &inner_full);
                if ok {
                    return (true, format!("sudo 提权 + {reason}"));
                }
            }
        }
        check_with_shell_wrapper(&self.tables.destructive_rules, parts, full_cmd, self.tables)
    }

    /// 检查是否为危险命令。
    ///
    /// sudo 递归：所有 sudo 子命令视为 dangerous（destructive 层已优先检查）。
    fn is_dangerous(&self, parts: &[String], full_cmd: &str) -> (bool, String) {
        if !parts.is_empty() && path_name(&parts[0]) == "sudo" && parts.len() > 1 {
            return (true, format!("sudo 提权执行: {}", parts[1..].join(" ")));
        }
        check_with_shell_wrapper(&self.tables.dangerous_rules, parts, full_cmd, self.tables)
    }

    /// 合并子命令：destructive / dangerous 取最严；safe 要求全部安全。
    fn classify_chain(&self, command: &str, segments: &[String]) -> Classification {
        let mut results: Vec<Classification> = Vec::new();
        for seg in segments {
            if seg.is_empty() {
                results.push(pack("default", "空的命令片段", command, None));
                continue;
            }
            if seg == command {
                results.push(self.classify_simple(seg));
                continue;
            }
            results.push(self.classify(seg));
        }

        for level in ["destructive", "dangerous"] {
            for item in &results {
                if item.decision == level {
                    return pack(level, item.reason.clone(), command, None);
                }
            }
        }

        if results.iter().all(|item| item.decision == "safe") {
            return pack("safe", "链式命令中所有命令都是安全的", command, None);
        }
        // 链式命令不继承单段的自动补权，避免前缀把网络权限带给后续命令。
        pack("default", "链式命令含未归类片段，使用默认沙箱策略", command, None)
    }

    // --- 主入口 ---

    /// 分类命令，返回四层分类结果 + 基础策略 + 额外权限。
    ///
    /// 顶层链式命令先拆段再合并。跨分隔符的整句模式（fork bomb）仍对原文做
    /// destructive 检查，避免拆开后漏掉。
    pub fn classify(&self, command: &str) -> Classification {
        let segments = chain::split_chain(command);
        let segments = match segments {
            Some(segments) => segments,
            None => return self.classify_simple(command),
        };

        let parts = parse_command(command);
        let (ok, reason) = self.is_destructive(&parts, command);
        if ok {
            return pack("destructive", reason, command, None);
        }
        self.classify_chain(command, &segments)
    }

    /// 单条命令分类（不再按链式分隔符拆开）。
    fn classify_simple(&self, command: &str) -> Classification {
        let parts = parse_command(command);

        let (ok, reason) = self.is_destructive(&parts, command);
        if ok {
            return pack("destructive", reason, command, None);
        }

        let (ok, reason) = self.is_dangerous(&parts, command);
        if ok {
            return pack("dangerous", reason, command, None);
        }

        let (ok, reason) = safe::is_safe(&parts, command, self.tables);
        if ok {
            return pack("safe", reason, command, None);
        }

        // default: 唯一允许自动补权限的类别。
        let additional = permissions::get_additional_permissions(&parts, self.tables);
        pack(
            "default",
            "未匹配已知分类，使用默认沙箱策略",
            command,
            additional,
        )
    }
}

/// 统一规则匹配引擎（对应 Python `RuleEngine`）。
pub struct RuleEngine;

impl RuleEngine {
    /// 检查命令是否匹配规则，返回 (matched, reason)。
    pub fn match_rule(rule: &Rule, parts: &[String], full_cmd: &str) -> (bool, String) {
        engine::match_rule(rule, parts, full_cmd)
    }
}
