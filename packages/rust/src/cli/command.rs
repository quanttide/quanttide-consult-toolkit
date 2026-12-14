use std::path::PathBuf;

use clap::Subcommand;

/// solution 子树的命令定义：五动词，命令形状的唯一事实源。
#[derive(Debug, Clone, Subcommand)]
pub enum SolutionCommand {
    /// 列清单（读公开）
    List {
        /// 只看某个父方案下的子方案
        #[arg(long)]
        parent: Option<String>,
    },

    /// 看一条：id 或 name（读公开）
    Get { target: String },

    /// 新建：文件是一条方案的 JSON
    Create { file: PathBuf },

    /// 整条替换：文件就是替换后的完整方案
    Update { target: String, file: PathBuf },

    /// 删除：只删这一条
    Delete { target: String },
}
