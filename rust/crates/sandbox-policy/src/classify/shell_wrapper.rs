//! shell wrapper 递归检查（Python `_extract_shell_commands` / `_check_rules` /
//! `_check_with_shell_wrapper`）。

use super::chain::split_shell_script;
use super::engine::match_rule;
use super::result::path_name;
use crate::rules::{Rule, RuleTables};

/// 从 `bash -c "..."` 形式提取内部命令。
///
/// 脚本里出现不安全操作符（重定向、反引号、`$(` 等）时返回 None，
/// 即不做安全拆分、不递归。
pub fn extract_shell_commands(parts: &[String], tables: &RuleTables) -> Option<Vec<Vec<String>>> {
    if parts.len() < 3 {
        return None;
    }

    let cmd = path_name(&parts[0]);
    if !matches!(cmd.as_str(), "bash" | "sh" | "zsh") {
        return None;
    }
    if parts[1] != "-c" && parts[1] != "-lc" {
        return None;
    }

    let script = &parts[2];
    if tables
        .shell_unsafe_operators
        .iter()
        .any(|op| script.contains(op.as_str()))
    {
