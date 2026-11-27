//! sandbox-policy bin 入口。
//!
//! Python 侧有两个入口：`sandbox_policy.cli:main`（console_script）与
//! `python -m sandbox_policy`（`__main__.py`），二者最终都落到同一套
//! argparse/clap 子命令。Rust 版由 main.rs 声明模块树并转发到 `__main__`。

mod __main__;
mod classify;
mod cli;
mod policy;
mod rules;

fn main() {
    __main__::python_m_entry();
}
