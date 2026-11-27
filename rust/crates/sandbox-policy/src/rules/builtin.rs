//! 内置规则表（Python `rules.py` 中的常量定义）。

use std::collections::HashSet;

use super::{Grant, Rule};

/// 构造仅含 command + reason 的简单规则。
fn cmd_rule(command: &str, reason: &str) -> Rule {
    Rule {
        command: Some(command.to_string()),
        reason: Some(reason.to_string()),
        ..Default::default()
    }
}

/// 毁灭性命令 - 直接 DENY。
pub fn destructive_rules() -> Vec<Rule> {
    vec![
        cmd_rule("fdisk", "磁盘分区"),
        cmd_rule("parted", "磁盘分区"),
        cmd_rule("gdisk", "磁盘分区"),
        cmd_rule("cfdisk", "磁盘分区"),
        Rule {
            command_prefix: Some("mkfs".to_string()),
            reason: Some("磁盘格式化".to_string()),
            ..Default::default()
        },
        cmd_rule("shutdown", "关机"),
        cmd_rule("reboot", "重启"),
        cmd_rule("poweroff", "关机"),
        cmd_rule("halt", "停机"),
        cmd_rule("init", "系统初始化"),
        Rule {
            command: Some("rm".to_string()),
            flags: Some(vec![
                "-f".to_string(),
                "-rf".to_string(),
                "-fr".to_string(),
            ]),
            target_in: Some(
                [
                    "/",
                    "/*",
                    "/etc",
                    "/usr",
                    "/var",
                    "/boot",
                    "/bin",
                    "/sbin",
                    "/lib",
                    "/lib64",
                    "/root",
                    "/home",
                ]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ),
            reason: Some("删除系统关键目录".to_string()),
            ..Default::default()
        },
