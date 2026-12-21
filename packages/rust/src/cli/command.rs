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

/// consultation 子树的命令定义：查看团队成员的咨询并回答。
#[derive(Debug, Clone, Subcommand)]
pub enum ConsultationCommand {
    /// 列咨询单（读公开）
    List {
        /// 只看某个状态：pending / in_progress / verifying / resolved
        #[arg(long)]
        status: Option<String>,
        /// 只看关联某方案的咨询
        #[arg(long)]
        solution: Option<String>,
        /// 只看某位提问人的咨询
        #[arg(long)]
        owner: Option<String>,
        /// 只看是否阻塞工作：true / false
        #[arg(long)]
        urgent: Option<bool>,
    },

    /// 看一条咨询单
    Get { id: String },

    /// 新建咨询单：文件是一条咨询单 JSON（要登录）
    Create { file: PathBuf },

    /// 直接答复：写答复进交付并进入待验证
    Reply {
        id: String,
        /// 答复正文
        #[arg(long)]
        text: String,
    },

    /// 采用方案并开始实施：按关联方案的验收标准初始化勾选
    Adopt {
        id: String,
        /// 方案 name（必须已存在）
        #[arg(long)]
        solution: String,
    },

    /// 勾选或取消实施步骤（从 1 开始计数）
    Check {
        id: String,
        /// 第几步（1 起始）
        #[arg(long)]
        step: usize,
        /// 取消勾选
        #[arg(long)]
        undo: bool,
    },

    /// 提交交付物并进入待验证
    Deliver {
        id: String,
        /// 交付物说明或资料链接
        #[arg(long)]
        text: String,
    },

    /// 提交效果反馈：resolved / partial / unresolved
    Feedback {
        id: String,
        /// 反馈结果：resolved / partial / unresolved
        #[arg(long)]
        result: String,
        /// 试用前后有什么变化
        #[arg(long)]
        note: Option<String>,
        /// 验证记录或链接
        #[arg(long)]
        proof: Option<String>,
    },

    /// 删除一条咨询（要登录）
    Delete { id: String },
}
