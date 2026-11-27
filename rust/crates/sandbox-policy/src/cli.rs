//! sandbox-policy 命令行（Python `cli.py` 的 clap 重写）。

use clap::{Parser, Subcommand};

use crate::classify::CommandClassifier;
use crate::policy::generate_sandbox_policy;

/// 分类命令，或生成 linux-sandbox 策略。
#[derive(Debug, Parser)]
#[command(
    name = "sandbox-policy",
    about = "命令分类与 linux-sandbox 策略生成",
    disable_help_subcommand = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub verb: Verb,
}

#[derive(Debug, Subcommand)]
pub enum Verb {
    /// 四层命令分类
    Classify {
        /// 要分类的 shell 命令
        command: String,
        /// 输出 JSON
        #[arg(long)]
        json: bool,
    },
    /// 生成 linux-sandbox 策略
    Policy {
        /// 要执行的 shell 命令
        command: String,
        /// 命令的工作目录（绝对路径）
        #[arg(long)]
        cwd: String,
    },
}

/// 命令行主入口，返回进程退出码。
pub fn run() -> i32 {
    let cli = Cli::parse();
    match cli.verb {
        Verb::Classify { command, json } => {
            run_classify(&command, json);
            0
        }
        Verb::Policy { command, cwd } => {
            run_policy(&command, &cwd);
            0
        }
    }
}

fn run_classify(command: &str, as_json: bool) {
