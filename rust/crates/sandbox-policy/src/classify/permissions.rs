//! 额外权限转换与查找（Python `_convert_grant` / `_get_additional_permissions`）。

use super::result::{path_name, AdditionalPermissions, FileSystemPermission, NetworkPermission};
use crate::rules::{Grant, RuleTables};

/// 将规则的 grant 格式转为 additional_permissions 格式（对应 `_convert_grant`）。
///
/// grant 为空（无网络、无写路径）时返回 None。
pub fn convert_grant(grant: Option<&Grant>) -> Option<AdditionalPermissions> {
    let grant = grant?;
    let mut result = AdditionalPermissions::default();
    if grant.network == Some(true) {
        result.network = Some(NetworkPermission { enabled: true });
    }
    if let Some(write_paths) = &grant.write_paths {
        if !write_paths.is_empty() {
            result.file_system = Some(FileSystemPermission {
                write: write_paths.clone(),
                read: Vec::new(),
            });
        }
    }
    if result.network.is_none() && result.file_system.is_none() {
        None
    } else {
        Some(result)
    }
}

/// 从 PERMISSION_RULES 查找匹配的额外权限（优先匹配更具体的规则）。
///
/// 对应 `_get_additional_permissions`：命中 command（及可选的
/// subcommands / args_contain 附加条件）后返回转换结果。
pub fn get_additional_permissions(
    parts: &[String],
    tables: &RuleTables,
) -> Option<AdditionalPermissions> {
    if parts.is_empty() {
        return None;
    }
    let cmd = path_name(&parts[0]);
    let args = &parts[1..];

    for rule in &tables.permission_rules {
        if rule.command.as_deref() != Some(cmd.as_str()) {
            continue;
        }
        // 子命令匹配。
        if let Some(subcommands) = &rule.subcommands {
            let subcmd = args.iter().find(|arg| !arg.starts_with('-'));
            match subcmd {
                Some(subcmd) if subcommands.contains(subcmd) => {}
                _ => continue,
            }
        }
        // args_contain 匹配（参数须包含指定值，精确成员匹配）。
        if let Some(args_contain) = &rule.args_contain {
            if !args_contain.iter().any(|pattern| args.contains(pattern)) {
                continue;
            }
        }
        return convert_grant(rule.grant.as_ref());
    }
    None
}
