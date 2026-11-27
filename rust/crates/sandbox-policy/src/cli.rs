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
