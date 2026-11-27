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
            return (false, String::new());
        }
    }

    // args_contain: 参数含这些子串（OR 逻辑；带空格模式为 AND 精确匹配）。
    if let Some(patterns) = &rule.args_contain {
        let mut found = false;
        for pattern in patterns {
            if pattern.contains(' ') {
                // "空格模式"：拆出的每个词都须是独立参数。
                if pattern
                    .split_whitespace()
                    .all(|word| args.iter().any(|arg| arg == word))
                {
                    found = true;
                    break;
                }
            } else if args.iter().any(|arg| arg.contains(pattern.as_str())) {
                found = true;
                break;
            }
        }
        if !found {
            return (false, String::new());
        }
    }

    (true, reason)
}

/// 当前平台是否匹配规则的 os 字段（对应 Python 的 `sys.platform` 比较）。
fn is_current_os(os: &str) -> bool {
    let platform = if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(target_os = "windows") {
        "win32"
    } else {
        "unknown"
    };
    platform == os
}
