//! 统一规则匹配引擎（Python `RuleEngine`）——支持规则中所有 Match Schema 字段。

use super::result::path_name;

/// 检查命令是否匹配规则，返回 (matched, reason)。
pub fn match_rule(
    rule: &crate::rules::Rule,
    parts: &[String],
    full_cmd: &str,
) -> (bool, String) {
    if parts.is_empty() {
        return (false, String::new());
    }

    let cmd = path_name(&parts[0]);
    let args = &parts[1..];
    let reason = rule.reason.clone().unwrap_or_default();

    // OS 限制。
    if let Some(os) = &rule.os {
        if !is_current_os(os) {
            return (false, String::new());
        }
    }

    // --- 主匹配条件（互斥） ---

    // pattern: 全命令字面子串匹配。
    if let Some(pattern) = &rule.pattern {
        return (full_cmd.contains(pattern.as_str()), reason);
    }

    // command_prefix: 前缀匹配（mkfs.ext4 等）。
    if let Some(prefix) = &rule.command_prefix {
        return (cmd.starts_with(prefix.as_str()), reason);
    }

    // command: 精确匹配可执行文件名。
    if let Some(command) = &rule.command {
        if cmd != *command {
            return (false, String::new());
        }
    } else {
        return (false, String::new());
