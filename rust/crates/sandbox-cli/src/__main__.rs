//! Allow running as `python -m opensandbox_cli` (对应 Python `__main__.py`)。
//!
//! Python 版从 `main.py` 导入 `cli` 并调用；Rust 版转发到 crate 根的
//! `main()`（bin 入口即 CLI 主函数）。保留此模块以维持与 Python
//! 文件树的一一对应。

/// 模块入口：执行 CLI 主函数（等价 `cli()`）。
#[allow(dead_code)]
pub fn python_m_entry() {
    crate::main()
}
