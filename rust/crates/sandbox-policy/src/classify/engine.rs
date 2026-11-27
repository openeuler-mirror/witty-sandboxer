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
    }

    // --- 附加条件（AND 逻辑，全部满足才命中） ---

    // recursive: sudo 等递归检查子命令。
    if rule.recursive == Some(true) && parts.len() > 1 {
        return (true, reason);
    }

    // first_arg_in: 第一个参数须在列表中。
    if let Some(first_arg_in) = &rule.first_arg_in {
        match args.first() {
            Some(first) if first_arg_in.contains(first) => {}
            _ => return (false, String::new()),
        }
    }

    // flags: 含这些 flag 才命中（OR 逻辑）。
    if let Some(flags) = &rule.flags {
        if !args.iter().any(|arg| flags.contains(arg)) {
            return (false, String::new());
        }
    }

    // subcommands: 子命令匹配（第一个非 flag 参数）。
    if let Some(subcommands) = &rule.subcommands {
        let subcmd = args.iter().find(|arg| !arg.starts_with('-'));
        match subcmd {
            Some(subcmd) if subcommands.contains(subcmd) => {}
            _ => return (false, String::new()),
        }
    }

    // target_in: 位置参数在此列表中（含子路径）。
    if let Some(target_in) = &rule.target_in {
        let hit = args
            .iter()
            .filter(|arg| !arg.starts_with('-'))
            .any(|target| {
                target_in
                    .iter()
                    .any(|dir| target == dir || target.starts_with(&format!("{dir}/")))
            });
        if !hit {
