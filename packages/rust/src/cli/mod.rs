//! CLI integration：feature `cli` 时可用，才引入 clap。
//!
//! 命令形状归 SDK；应用负责全局参数与凭据，把 [`SolutionRepository`] 造好，
//! 再调 [`execute`] 拿到终端输出与退出码。
//!
//! [`SolutionRepository`]: crate::SolutionRepository

mod command;
mod consultation;
mod execute;
mod input;
mod render;

pub use command::{ConsultationCommand, SolutionCommand};
pub use consultation::execute_consultation;
pub use execute::execute;
pub use render::{
    render_consultation, render_consultation_list, render_consultation_receipt, render_list,
    render_receipt, render_solution,
};
