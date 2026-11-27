//! 沙箱策略生成器 — 一步完成命令分类 + linux-sandbox 命令行生成
//! （Python `policy.py` 的 Rust 重写）。
//!
//! 输入一条 shell 命令和工作目录，输出：
//! - destructive → deny（拒绝执行）
//! - 其他分类   → sandbox（含完整的 linux-sandbox 命令行参数）
//!
//! 命令行入口是 `sandbox-policy policy`。分类器来自同包 classify 模块。

mod argv;
mod entries;
mod summary;

use serde_json::{json, Value};

use crate::classify::{Classification, CommandClassifier};

/// 根据分类结果 + cwd 生成 linux-sandbox 命令行参数（Python `SandboxPolicyBuilder`）。
pub struct SandboxPolicyBuilder;

impl SandboxPolicyBuilder {
    /// 根据分类结果生成最终的沙箱策略。
    ///
    /// 返回格式：
    /// - destructive: `{"decision": "deny", "classification": "destructive", "reason": "..."}`
    /// - 其他:       `{"decision": "sandbox", "classification": "...", "reason": "...",
    ///                "sandbox_argv": [...], "sandbox_command": "..."}`
    pub fn build(classification: &Classification, cwd: &str) -> Value {
        let decision = classification.decision.as_str();
        let reason = classification.reason.as_str();
        let command = classification.command.as_str();

        if decision == "destructive" {
            return json!({
                "decision": "deny",
                "classification": "destructive",
                "reason": reason,
            });
        }

        let sandbox_mode = if decision == "safe" {
            "read-only"
        } else {
            "workspace-write"
        };

        let filesystem_policy =
            entries::build_filesystem_policy(decision, &classification.additional_permissions);
        let network_policy =
            entries::build_network_policy(decision, &classification.additional_permissions);

        let sandbox_argv =
            argv::build_argv(cwd, &filesystem_policy, &network_policy, command);
        let sandbox_command =
            argv::build_shell_command(cwd, &filesystem_policy, &network_policy, command);
        let sandbox_summary =
            summary::build_summary(sandbox_mode, &network_policy, &filesystem_policy);

        json!({
            "decision": "sandbox",
            "classification": decision,
            "sandbox_mode": sandbox_mode,
            "reason": reason,
            "sandbox_summary": sandbox_summary,
            "sandbox_argv": sandbox_argv,
            "sandbox_command": sandbox_command,
        })
    }
}

/// 一步完成：命令分类 → 沙箱策略生成。
pub fn generate_sandbox_policy(command: &str, cwd: &str) -> Value {
    let classification = CommandClassifier::new().classify(command);
    SandboxPolicyBuilder::build(&classification, cwd)
}
