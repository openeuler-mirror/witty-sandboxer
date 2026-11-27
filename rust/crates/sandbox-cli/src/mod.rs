//! Modules of `opensandbox_cli/.` (generated module tree).
//!
//! 与 Python 源文件一一对应（顶层无 skills.py，skills 子命令位于
//! `commands/skills.rs`）：
//! - `__main__.rs` ← `__main__.py`
//! - `client.rs` / `config.rs` / `main.rs` / `output.rs` /
//!   `skill_registry.rs` / `utils.rs` ← 同名 `.py`
//! - `commands/` ← `commands/` 包

pub mod __main__;
pub mod client;
pub mod commands;
pub mod config;
pub mod main;
pub mod output;
pub mod skill_registry;
pub mod utils;
