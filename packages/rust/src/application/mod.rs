//! 应用层：方案存取的 Port、应用层错误与目标定位。
//!
//! 纯逻辑不碰 HTTP，全同步；依赖 Domain，不碰 clap。

pub mod consultation;
pub mod error;
pub mod repository;
pub mod resolve;
pub mod target;

pub use consultation::{ConsultationFilter, ConsultationRepository};
pub use error::ApplicationError;
pub use repository::{RepositoryError, SolutionRepository};
pub use resolve::resolve;
pub use target::Target;
