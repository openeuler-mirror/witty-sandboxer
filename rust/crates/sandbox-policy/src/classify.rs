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
