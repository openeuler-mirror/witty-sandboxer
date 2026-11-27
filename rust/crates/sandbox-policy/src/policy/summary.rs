//! 策略摘要生成（Python `_build_summary`）。

use serde_json::Value;

/// 生成人类可读的策略摘要（供 AI 解释使用）。
///
/// 形如 `read-only 模式 | 网络: 禁止`，default 分类授权后附加额外写路径。
pub fn build_summary(
    sandbox_mode: &str,
    network_policy: &str,
    filesystem_policy: &Value,
) -> String {
    let network_label = if network_policy == "enabled" {
        "开启"
    } else {
        "禁止"
    };

    let mut extra_write_paths: Vec<String> = Vec::new();
    if let Some(entries) = filesystem_policy["entries"].as_array() {
        for entry in entries {
            let is_write = entry["access"] == "write";
            let is_path = entry["path"]["type"] == "path";
            if is_write && is_path {
                if let Some(path) = entry["path"]["path"].as_str() {
                    extra_write_paths.push(path.to_string());
                }
            }
        }
    }

    let mut parts = vec![
        format!("{sandbox_mode} 模式"),
        format!("网络: {network_label}"),
    ];
    if !extra_write_paths.is_empty() {
        parts.push(format!("额外写路径: {}", extra_write_paths.join(", ")));
    }

    parts.join(" | ")
}
