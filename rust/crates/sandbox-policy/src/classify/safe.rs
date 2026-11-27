//! 安全命令检测（Python `_is_safe_command` / `_is_safe`，含 git / sed 特殊处理）。

use super::result::{path_name, AdditionalPermissions};
use super::shell_wrapper::extract_shell_commands;
use crate::rules::RuleTables;

/// 单条命令安全检查（frozenset + 条件规则 + 特殊处理）。
pub fn is_safe_command(parts: &[String], tables: &RuleTables) -> (bool, String) {
    if parts.is_empty() {
        return (false, String::new());
    }
    let cmd = path_name(&parts[0]);
    let args = &parts[1..];

    // 1. 无条件安全命令。
    if tables.safe_commands.contains(&cmd) {
        return (true, format!("安全命令: {cmd}"));
    }
    if cfg!(target_os = "linux") && tables.safe_commands_linux.contains(&cmd) {
        return (true, format!("安全命令(Linux): {cmd}"));
    }

    // 2. 条件安全命令（deny_args / deny_arg_prefixes 检查）。
    for rule in &tables.safe_conditional {
        if rule.command.as_deref() != Some(cmd.as_str()) {
            continue;
        }
        let deny_args = rule.deny_args.clone().unwrap_or_default();
        let deny_prefixes = rule.deny_arg_prefixes.clone().unwrap_or_default();
        let mut denied = false;
        for arg in args {
            // 精确匹配。
            if deny_args.contains(arg) {
                denied = true;
                break;
            }
            // = 结尾做前缀匹配（--output= 匹配 --output=file.txt）。
            if deny_args
                .iter()
                .any(|d| d.ends_with('=') && arg.starts_with(d.as_str()))
            {
                denied = true;
                break;
            }
            // 前缀匹配（-o 匹配 -ofile.txt）。
            if deny_prefixes
                .iter()
                .any(|p| arg.starts_with(p.as_str()) && arg.chars().count() > p.chars().count())
            {
                denied = true;
                break;
            }
        }
        if denied {
            return (false, String::new());
        }
        let reason = rule
            .reason
            .clone()
            .unwrap_or_else(|| format!("条件安全: {cmd}"));
        return (true, reason);
    }

    // 3. git 特殊处理：非危险 / 非网络子命令视为安全。
    if cmd == "git" {
        let subcmd = args.iter().find(|arg| !arg.starts_with('-'));
        let dangerous_subcmds = ["clean"];
        let network_subcmds = ["clone", "fetch", "pull", "push"];
        return match subcmd {
            None => (true, "安全 git 操作: git ".to_string()),
            Some(subcmd) => {
                if !dangerous_subcmds.contains(&subcmd.as_str())
                    && !network_subcmds.contains(&subcmd.as_str())
                {
                    (true, format!("安全 git 操作: git {subcmd}"))
                } else {
                    (false, String::new())
                }
            }
        };
    }

