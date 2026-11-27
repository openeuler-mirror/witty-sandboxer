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
        Rule {
            command: Some("dd".to_string()),
            args_contain: Some(
                [
                    "of=/dev/sd",
                    "of=/dev/nvme",
                    "of=/dev/hd",
                    "of=/dev/vd",
                ]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ),
            reason: Some("写入块设备".to_string()),
            ..Default::default()
        },
        Rule {
            command: Some("kill".to_string()),
            args_contain: Some(vec!["-9 -1".to_string(), "-KILL -1".to_string()]),
            reason: Some("杀死所有进程".to_string()),
            ..Default::default()
        },
        Rule {
            command: Some("kill".to_string()),
            target_in: Some(vec!["1".to_string()]),
            reason: Some("杀死 init 进程".to_string()),
            ..Default::default()
        },
        Rule {
            pattern: Some(":(){ :|:& };:".to_string()),
            reason: Some("Fork 炸弹".to_string()),
            ..Default::default()
        },
        Rule {
            pattern: Some(":(){ :|:".to_string()),
            reason: Some("Fork 炸弹变种".to_string()),
            ..Default::default()
        },
    ]
}

/// 危险命令 - 沙箱执行（cwd + /tmp 可写，禁止网络）。
pub fn dangerous_rules() -> Vec<Rule> {
    vec![
        Rule {
            command: Some("rm".to_string()),
            first_arg_in: Some(
                ["-f", "-rf", "-fr", "-r"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
            reason: Some("删除文件或目录".to_string()),
            ..Default::default()
        },
        cmd_rule("chmod", "修改文件权限"),
        cmd_rule("chown", "修改文件归属"),
        Rule {
            command: Some("find".to_string()),
            args_contain: Some(
                ["-delete", "-exec", "-execdir", "-ok", "-okdir"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
            reason: Some("find 执行删除或外部命令".to_string()),
            ..Default::default()
        },
        Rule {
            command: Some("sed".to_string()),
            flags: Some(vec!["-i".to_string()]),
            reason: Some("sed 原地修改文件".to_string()),
            ..Default::default()
        },
        Rule {
            command: Some("git".to_string()),
            subcommands: Some(vec!["clean".to_string()]),
            reason: Some("git clean 删除未跟踪文件".to_string()),
            ..Default::default()
        },
        cmd_rule("sudo", "提权执行"),
    ]
}

/// 安全命令 - 只读模板（禁网）。
pub fn safe_commands() -> HashSet<String> {
    [
        "cat", "cd", "cut", "echo", "expr", "false", "grep", "head", "id", "ls", "nl",
        "paste", "pwd", "rev", "seq", "stat", "tail", "tr", "true", "uname", "uniq",
        "wc", "which", "whoami",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// 仅 Linux 的安全命令。
pub fn safe_commands_linux() -> HashSet<String> {
    ["numfmt", "tac"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// 条件安全命令（git 和 sed 有 special_handler，在代码中单独处理）。
pub fn safe_conditional() -> Vec<Rule> {
    vec![
        Rule {
            command: Some("base64".to_string()),
            deny_args: Some(
                ["-o", "--output", "--output="]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
            deny_arg_prefixes: Some(vec!["-o".to_string()]), // -ob64.txt 形式
            reason: Some("Base64 编解码（无输出重定向）".to_string()),
            ..Default::default()
        },
        Rule {
            command: Some("find".to_string()),
            deny_args: Some(
                [
                    "-exec",
                    "-execdir",
                    "-ok",
                    "-okdir",
                    "-delete",
                    "-fls",
                    "-fprint",
                    "-fprint0",
                    "-fprintf",
                ]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ),
            reason: Some("文件查找（不含执行/删除参数）".to_string()),
            ..Default::default()
        },
        Rule {
            command: Some("rg".to_string()),
            deny_args: Some(
                [
                    "--pre",
                    "--pre=",
                    "--hostname-bin",
                    "--hostname-bin=",
                    "--search-zip",
                    "-z",
                ]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ),
            reason: Some("Ripgrep（不含外部命令调用）".to_string()),
            ..Default::default()
        },
    ]
}

/// Shell 不安全操作符（用于 bash -c 解析）。
pub fn shell_unsafe_operators() -> Vec<String> {
    [">", "<", ">>", "(", ")", "`", "$("]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// 允许出现在安全链式命令中的分隔符。
pub fn shell_safe_operators() -> Vec<String> {
    ["&&", "||", ";", "|"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// 额外权限配置 - default 命令的网络/路径权限。
/// 更具体的规则放前面，优先匹配。
pub fn permission_rules() -> Vec<Rule> {
    vec![
        // 网络 + 额外写路径（更具体的规则放前面，优先匹配）
        Rule {
            command: Some("npm".to_string()),
            subcommands: Some(vec!["install".to_string()]),
            args_contain: Some(
                ["-g", "--global"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: Some(
                    ["/usr/local/lib/node_modules", "/usr/local/bin"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                ),
            }),
            ..Default::default()
        },
        Rule {
            command: Some("pip".to_string()),
            subcommands: Some(vec!["install".to_string()]),
            args_contain: Some(vec!["--system".to_string()]),
            grant: Some(Grant {
                network: Some(true),
                write_paths: Some(
                    ["/usr/lib/python3", "/usr/local/lib/python3"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                ),
            }),
            ..Default::default()
        },
        Rule {
            command: Some("docker".to_string()),
            subcommands: Some(
                ["build", "run", "compose"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: Some(vec!["/var/lib/docker".to_string()]),
            }),
            ..Default::default()
        },
        // 网络权限（通用规则）
        Rule {
            command: Some("cargo".to_string()),
            subcommands: Some(
                ["build", "run", "test", "fetch", "update", "install", "add"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("npm".to_string()),
            subcommands: Some(
                ["install", "ci", "update", "audit"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("yarn".to_string()),
            subcommands: Some(
                ["install", "add", "upgrade"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("pnpm".to_string()),
            subcommands: Some(
                ["install", "add", "update"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("pip".to_string()),
            subcommands: Some(
                ["install", "download"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("pip3".to_string()),
            subcommands: Some(
                ["install", "download"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("go".to_string()),
            subcommands: Some(
                ["get", "mod", "install"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("gem".to_string()),
            subcommands: Some(
                ["install", "update"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("bundle".to_string()),
            subcommands: Some(
                ["install", "update"].iter().map(|s| s.to_string()).collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("curl".to_string()),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("wget".to_string()),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
        Rule {
            command: Some("git".to_string()),
            subcommands: Some(
                ["clone", "fetch", "pull", "push"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
            grant: Some(Grant {
                network: Some(true),
                write_paths: None,
            }),
            ..Default::default()
        },
    ]
}
