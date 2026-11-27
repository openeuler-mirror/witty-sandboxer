//! 用户扩展规则（Python `rules.py` 的 `_reserve_builtin` / `_clean_rule` /
//! `_apply_user_rules` 系列）。
//!
//! Python 在模块导入时读取 `rules.yaml`；Rust 版在 `RULE_TABLES` 首次初始化时
//! 解析编译期嵌入的同名文件（内容与 Python 仓库保持一致）。

use std::collections::HashSet;

use serde_yaml::Value;

use super::{Grant, Rule, RuleTables};

/// 与 Python 仓库同步的默认 `rules.yaml`（示例全部被注释，实际为空配置）。
const USER_RULES_YAML: &str = include_str!("../rules.yaml");

/// 规则允许的全部字段。
const RULE_FIELDS: &[&str] = &[
    "command",
    "command_prefix",
    "pattern",
    "os",
    "recursive",
    "first_arg_in",
    "flags",
    "subcommands",
    "target_in",
    "args_contain",
    "deny_args",
    "deny_arg_prefixes",
    "reason",
    "grant",
];

/// 值为字符串列表的字段。
const LIST_FIELDS: &[&str] = &[
    "first_arg_in",
    "flags",
    "subcommands",
    "target_in",
    "args_contain",
    "deny_args",
    "deny_arg_prefixes",
];

/// 分类规则段（段名, 主键要求）。`"command"` 表示只能用 command 做主键。
const CLASSIFY_SECTIONS: &[(&str, &str)] = &[
    ("destructive", "any"),
    ("dangerous", "any"),
    ("safe_conditional", "command"),
];

fn warn(message: &str) {
    eprintln!("rules.yaml: {message}");
}

/// 内置主键登记表，供冲突判断使用。
struct Reserved {
    names: HashSet<String>,
    prefixes: HashSet<String>,
    patterns: HashSet<String>,
    operators: HashSet<String>,
}

impl Reserved {
    /// 把内置规则的主键登记下来（对应 `_reserve_builtin`）。
    fn from_tables(tables: &RuleTables) -> Self {
        let mut reserved = Reserved {
            names: HashSet::new(),
            prefixes: HashSet::new(),
            patterns: HashSet::new(),
            operators: HashSet::new(),
        };
        let builtin_rules = tables
            .destructive_rules
            .iter()
            .chain(tables.dangerous_rules.iter())
            .chain(tables.safe_conditional.iter())
            .chain(tables.permission_rules.iter());
        for rule in builtin_rules {
            if let Some(command) = &rule.command {
                reserved.names.insert(command.clone());
            }
            if let Some(prefix) = &rule.command_prefix {
                reserved.prefixes.insert(prefix.clone());
            }
            if let Some(pattern) = &rule.pattern {
                reserved.patterns.insert(pattern.clone());
            }
        }
        reserved.names.extend(tables.safe_commands.iter().cloned());
        reserved
            .names
            .extend(tables.safe_commands_linux.iter().cloned());
        reserved
            .operators
            .extend(tables.shell_unsafe_operators.iter().cloned());
        reserved
            .operators
            .extend(tables.shell_safe_operators.iter().cloned());
        reserved
    }

    /// 命令名与内置 command / command_prefix 重叠则视为冲突。
    fn name_conflicts(&self, name: &str) -> bool {
        if self.names.contains(name) || self.prefixes.contains(name) {
            return true;
        }
        self.prefixes.iter().any(|prefix| name.starts_with(prefix))
    }

    /// 前缀会命中已有命令或前缀时视为冲突，避免放宽内置分类。
    fn prefix_conflicts(&self, prefix: &str) -> bool {
        if self.name_conflicts(prefix) {
            return true;
        }
        if self
            .prefixes
            .iter()
            .any(|owned| prefix.starts_with(owned) || owned.starts_with(prefix))
        {
            return true;
        }
        self.names.iter().any(|command| command.starts_with(prefix))
    }
}

/// 顶层：内置表 + `rules.yaml` 合并入口（对应模块导入时的两个调用）。
pub fn apply_user_rules(tables: &mut RuleTables) {
    let document = load_user_document();
    let mut reserved = Reserved::from_tables(tables);

    // 未知顶层字段告警。
    let known: HashSet<&str> = [
        "destructive",
        "dangerous",
        "safe_conditional",
        "safe_commands",
        "safe_commands_linux",
        "permissions",
        "shell_unsafe_operators",
        "shell_safe_operators",
    ]
    .iter()
    .copied()
    .collect();
    for key in document.keys() {
        let key = key.as_str().unwrap_or_default();
        if !known.contains(key) {
            warn(&format!("未知字段 {key:?}，已忽略"));
        }
    }

    // 分类规则段。
    for (section, primary) in CLASSIFY_SECTIONS {
        for (index, raw) in section_items(&document, section).into_iter().enumerate() {
            if let Some(cleaned) = clean_rule(&raw, section, index, primary, &mut reserved) {
                match *section {
                    "destructive" => tables.destructive_rules.push(cleaned),
                    "dangerous" => tables.dangerous_rules.push(cleaned),
                    _ => tables.safe_conditional.push(cleaned),
                }
            }
        }
    }

    // 安全命令名单。
    let mut extra_safe: HashSet<String> = HashSet::new();
    let mut extra_linux: HashSet<String> = HashSet::new();
    extend_names(&document, "safe_commands", &mut reserved, &mut extra_safe);
    extend_names(
        &document,
        "safe_commands_linux",
        &mut reserved,
        &mut extra_linux,
    );

    // 权限晚于安全名单登记，同一命令不能同时变成 safe 又自动补权。
    for (index, raw) in section_items(&document, "permissions").into_iter().enumerate() {
        if let Some(cleaned) = clean_rule(&raw, "permissions", index, "command", &mut reserved) {
            tables.permission_rules.push(cleaned);
        }
    }

    // Shell 操作符。
    let mut extra_unsafe: HashSet<String> = HashSet::new();
    let mut extra_safe_ops: HashSet<String> = HashSet::new();
    extend_operators(
        &document,
        "shell_unsafe_operators",
        &mut reserved,
        &mut extra_unsafe,
    );
    extend_operators(
        &document,
        "shell_safe_operators",
        &mut reserved,
        &mut extra_safe_ops,
    );

    if !extra_safe.is_empty() {
        tables.safe_commands.extend(extra_safe);
    }
    if !extra_linux.is_empty() {
        tables.safe_commands_linux.extend(extra_linux);
    }
    if !extra_unsafe.is_empty() {
        tables.shell_unsafe_operators.extend(extra_unsafe);
    }
    if !extra_safe_ops.is_empty() {
        tables.shell_safe_operators.extend(extra_safe_ops);
    }
}

/// 解析 `rules.yaml`（对应 `_load_user_document`；解析错误时忽略整个文件）。
fn load_user_document() -> serde_yaml::Mapping {
    let loaded: Result<Value, _> = serde_yaml::from_str(USER_RULES_YAML);
    let value = match loaded {
        Ok(value) => value,
        Err(exc) => {
            warn(&format!("解析失败，已忽略整个文件 ({exc})"));
            return serde_yaml::Mapping::new();
        }
    };
    match value {
        Value::Null => serde_yaml::Mapping::new(),
        Value::Mapping(mapping) => mapping,
        _ => {
            warn("根节点必须是 mapping，已忽略整个文件");
            serde_yaml::Mapping::new()
        }
    }
}

/// 取出顶层列表段（非列表时告警并忽略）。
fn section_items(document: &serde_yaml::Mapping, key: &str) -> Vec<Value> {
    let value = match document.get(Value::String(key.to_string())) {
        None | Some(Value::Null) => return Vec::new(),
        Some(value) => value,
    };
    match value {
        Value::Sequence(items) => items.clone(),
        _ => {
            warn(&format!("{key} 必须是列表，已忽略"));
            Vec::new()
        }
    }
}

/// 校验字符串列表（对应 `_string_list`；非法时返回 None）。
fn string_list(value: &Value, where_: &str) -> Option<Vec<String>> {
    let items = match value {
        Value::Sequence(items) if !items.is_empty() => items,
        _ => {
            warn(&format!("{where_} 必须是非空字符串列表，已忽略该规则"));
            return None;
        }
    };
    let mut cleaned: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        match item.as_str() {
            Some(text) if !text.trim().is_empty() => cleaned.push(text.trim().to_string()),
            _ => {
                warn(&format!(
                    "{where_} 含非法条目 {item:?}，已忽略该规则"
                ));
                return None;
            }
        }
    }
    Some(cleaned)
}

/// 校验 grant（对应 `_clean_grant`）。
fn clean_grant(value: Option<&Value>, where_: &str) -> Option<Grant> {
    let mapping = match value {
        Some(Value::Mapping(mapping)) => mapping,
        _ => {
            warn(&format!("{where_} 必须是 mapping，已忽略该规则"));
            return None;
        }
    };

    // 未知字段告警。
    let known = [Value::String("network".to_string()), Value::String("write_paths".to_string())];
    let unknown: Vec<String> = mapping
        .keys()
        .filter(|key| !known.contains(*key))
        .map(|key| format!("{key:?}"))
        .collect();
    if !unknown.is_empty() {
        unknown.sort();
        warn(&format!("{where_} 含未知字段 {unknown:?}，已忽略这些字段"));
    }

    let mut grant = Grant::default();
    if let Some(network) = mapping.get(Value::String("network".to_string())) {
        match network {
            Value::Boolean(true) => grant.network = Some(true),
            _ => {
                warn(&format!("{where_}.network 只能为 true，已忽略该规则"));
                return None;
            }
        }
    }
    if let Some(paths) = mapping.get(Value::String("write_paths".to_string())) {
        let paths = string_list(paths, &format!("{where_}.write_paths"))?;
        grant.write_paths = Some(paths);
    }
    if grant.network.is_none() && grant.write_paths.is_none() {
        warn(&format!("{where_} 没有可生效的权限，已忽略该规则"));
        return None;
    }
    Some(grant)
}

/// 校验一条用户规则（对应 `_clean_rule`）。冲突或格式不对时返回 None。
fn clean_rule(
    raw: &Value,
    section: &str,
    index: usize,
    primary: &str,
    reserved: &mut Reserved,
) -> Option<Rule> {
    let where_ = format!("{section}[{index}]");
    let mapping = match raw {
        Value::Mapping(mapping) => mapping,
        _ => {
            warn(&format!("{where_} 必须是 mapping，已忽略"));
            return None;
        }
    };

    // 未知字段告警。
    let known_fields: Vec<Value> = RULE_FIELDS
        .iter()
        .map(|f| Value::String(f.to_string()))
        .collect();
    let unknown: Vec<String> = mapping
        .keys()
        .filter(|key| !known_fields.contains(key))
        .map(|key| format!("{key:?}"))
        .collect();
    if !unknown.is_empty() {
        unknown.sort();
        warn(&format!("{where_} 含未知字段 {unknown:?}，已忽略这些字段"));
    }

    // 主键检查。
    let primary_keys = ["pattern", "command_prefix", "command"];
    let present: Vec<&str> = primary_keys
        .iter()
        .copied()
        .filter(|key| mapping.contains_key(Value::String(key.to_string())))
        .collect();
    if primary == "command" {
        if present != ["command"] {
            warn(&format!("{where_} 只能使用 command 作为主键，已忽略"));
            return None;
        }
    } else if present.len() != 1 {
        warn(&format!(
            "{where_} 必须且只能有一个主键 command / command_prefix / pattern，已忽略"
        ));
        return None;
    }

    let kind = present[0];
    let identity = mapping
        .get(Value::String(kind.to_string()))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let identity = match identity {
        Some(identity) => identity.to_string(),
        None => {
            warn(&format!("{where_}.{kind} 必须是非空字符串，已忽略"));
            return None;
        }
    };

    // 冲突检查（内置规则优先）。
    match kind {
        "pattern" => {
            if reserved.patterns.contains(&identity) {
                warn(&format!("忽略 {where_}：pattern 与内置规则冲突"));
                return None;
            }
        }
        "command_prefix" => {
            if reserved.prefix_conflicts(&identity) {
                warn(&format!(
                    "忽略 {where_}：command_prefix {identity:?} 与内置规则冲突"
                ));
                return None;
            }
        }
        _ => {
            if reserved.name_conflicts(&identity) {
                warn(&format!("忽略 {where_}：command {identity:?} 与内置规则冲突"));
                return None;
            }
        }
    }

    let mut cleaned = Rule::default();
    match kind {
        "pattern" => {
            cleaned.pattern = Some(identity.clone());
        }
        "command_prefix" => {
            cleaned.command_prefix = Some(identity.clone());
        }
        _ => {
            cleaned.command = Some(identity.clone());
        }
    }

    // permissions 段的 reason 不是必须的。
    if section != "permissions" {
        let reason = mapping
            .get(Value::String("reason".to_string()))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        match reason {
            Some(reason) => cleaned.reason = Some(reason.to_string()),
            None => {
                warn(&format!("{where_} 缺少 reason，已忽略"));
                return None;
            }
        }
    }

    if let Some(os) = mapping.get(Value::String("os".to_string())) {
        match os.as_str().map(str::trim).filter(|s| !s.is_empty()) {
            Some(os) => cleaned.os = Some(os.to_string()),
            None => {
                warn(&format!("{where_}.os 必须是字符串，已忽略该规则"));
                return None;
            }
        }
    }
    if let Some(recursive) = mapping.get(Value::String("recursive".to_string())) {
        match recursive {
            Value::Boolean(flag) => cleaned.recursive = Some(*flag),
            _ => {
                warn(&format!("{where_}.recursive 必须是布尔值，已忽略该规则"));
                return None;
            }
        }
    }

    for key in LIST_FIELDS {
        if let Some(values) = mapping.get(Value::String(key.to_string())) {
            let values = string_list(values, &format!("{where_}.{key}"))?;
            match *key {
                "first_arg_in" => cleaned.first_arg_in = Some(values),
                "flags" => cleaned.flags = Some(values),
                "subcommands" => cleaned.subcommands = Some(values),
                "target_in" => cleaned.target_in = Some(values),
                "args_contain" => cleaned.args_contain = Some(values),
                "deny_args" => cleaned.deny_args = Some(values),
                _ => cleaned.deny_arg_prefixes = Some(values),
            }
        }
    }

    if section == "permissions" {
        let grant = clean_grant(
            mapping.get(Value::String("grant".to_string())),
            &format!("{where_}.grant"),
        )?;
        cleaned.grant = grant;
    }

    // 登记新主键，后续条目不能与其冲突。
    match kind {
        "pattern" => reserved.patterns.insert(identity),
        "command_prefix" => reserved.prefixes.insert(identity),
        _ => reserved.names.insert(identity),
    };
    Some(cleaned)
}

/// 扩展安全命令名单（对应 `_extend_names`）。
fn extend_names(
    document: &serde_yaml::Mapping,
    key: &str,
    reserved: &mut Reserved,
    target: &mut HashSet<String>,
) {
    for (index, raw) in section_items(document, key).into_iter().enumerate() {
        let where_ = format!("{key}[{index}]");
        let name = match raw.as_str().map(str::trim).filter(|s| !s.is_empty()) {
            Some(name) => name.to_string(),
            None => {
                warn(&format!("{where_} 必须是非空字符串，已忽略"));
                continue;
            }
        };
        if reserved.name_conflicts(&name) {
            warn(&format!("忽略 {where_}：{name:?} 与内置规则冲突"));
            continue;
        }
        target.insert(name.clone());
        reserved.names.insert(name);
    }
}

/// 扩展 Shell 操作符（对应 `_extend_operators`）。
fn extend_operators(
    document: &serde_yaml::Mapping,
    key: &str,
    reserved: &mut Reserved,
    target: &mut HashSet<String>,
) {
    for (index, raw) in section_items(document, key).into_iter().enumerate() {
        let where_ = format!("{key}[{index}]");
        let operator = match raw.as_str().map(str::trim).filter(|s| !s.is_empty()) {
            Some(operator) => operator.to_string(),
            None => {
                warn(&format!("{where_} 必须是非空字符串，已忽略"));
                continue;
            }
        };
        if reserved.operators.contains(&operator) {
            warn(&format!("忽略 {where_}：{operator:?} 与内置规则冲突"));
            continue;
        }
        target.insert(operator.clone());
        reserved.operators.insert(operator);
    }
}
