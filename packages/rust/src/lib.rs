//! quanttide-consult Rust 库
//!
//! 咨询管理领域 Rust 语言工具包，也是 Solution Management SDK。
//! 契约见 docs/api-references/rust.md，设计见 docs/dev-guide/rust.md。

pub mod application;
pub mod domain;

#[cfg(feature = "cli")]
pub mod cli;

#[cfg(feature = "http")]
pub mod http;

pub use application::{
    ApplicationError, ConsultationFilter, ConsultationRepository, RepositoryError,
    SolutionRepository, Target, resolve,
};
pub use domain::consultation::{
    Consultation, ConsultationFeedback, ConsultationStatus, FeedbackResult,
};
pub use domain::criteria::criteria;
pub use domain::solution::Solution;
pub use domain::validate::ValidationError;

/// 领域英文名
pub const DOMAIN: &str = "consulting-management";

/// 包版本（取自 `Cargo.toml`）
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
