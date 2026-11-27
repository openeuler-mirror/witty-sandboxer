//! `python -m sandbox_policy` 的对应入口（Python `__main__.py`）。
//!
//! 转发到 cli::run 并按其返回值退出。

/// 模块入口：执行命令行并退出进程。
pub fn python_m_entry() -> ! {
    let code = crate::cli::run();
    std::process::exit(code)
}
