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
