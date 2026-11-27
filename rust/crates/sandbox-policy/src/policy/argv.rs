//! linux-sandbox 命令行拼接（Python `_build_argv` / `_build_shell_command`）。

use serde_json::Value;

/// 沙箱可执行文件名（`LINUX_SANDBOX_BIN`）。
pub const LINUX_SANDBOX_BIN: &str = "linux-sandbox";

/// 拼接 linux-sandbox 命令行参数数组（供 subprocess 使用）。
///
/// `--file-system-sandbox-policy` 携带紧凑 JSON（无分隔空格，等价 Python
/// `separators=(",", ":")`）；命令本体经 shlex 拆分，失败时退化为空白拆分。
pub fn build_argv(
    cwd: &str,
    filesystem_policy: &Value,
    network_policy: &str,
    command: &str,
) -> Vec<String> {
    let filesystem_policy_json =
        serde_json::to_string(filesystem_policy).expect("filesystem policy 序列化");
    let network_policy_json = serde_json::to_string(network_policy).expect("network policy 序列化");

    let mut argv = vec![
        LINUX_SANDBOX_BIN.to_string(),
        "--sandbox-policy-cwd".to_string(),
        cwd.to_string(),
        "--file-system-sandbox-policy".to_string(),
        filesystem_policy_json,
        "--network-sandbox-policy".to_string(),
        network_policy_json,
        "--".to_string(),
    ];

    match shell_words::split(command) {
        Ok(words) => argv.extend(words),
        Err(_) => argv.extend(command.split_whitespace().map(str::to_string)),
    }

    argv
}

/// 生成人类可读的 shell 命令预览（隐藏冗长的 JSON 策略细节）。
pub fn build_shell_command(
    cwd: &str,
    filesystem_policy: &Value,
    network_policy: &str,
    command: &str,
) -> String {
    let entry_count = filesystem_policy["entries"]
        .as_array()
        .map(|entries| entries.len())
        .unwrap_or(0);
    format!(
        "linux-sandbox \
         --sandbox-policy-cwd {cwd} \
