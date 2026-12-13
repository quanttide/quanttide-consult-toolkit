//! quanttide-consult Rust 库
//!
//! 咨询管理领域 Rust 语言工具包。

pub mod solution;

pub use solution::{Solution, criteria};

/// 领域英文名
pub const DOMAIN: &str = "consulting-management";

/// 包版本（取自 `Cargo.toml`）
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
