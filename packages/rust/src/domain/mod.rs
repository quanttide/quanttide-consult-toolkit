//! 领域层：方案模型、校验与验收标准提取。
//!
//! 字段与校验的正本在 `docs/specification/solutions`，本层只做 Rust 侧表达。

pub mod consultation;
pub mod criteria;
pub mod solution;
pub mod validate;

pub use consultation::{Consultation, ConsultationFeedback, ConsultationStatus, FeedbackResult};
pub use criteria::criteria;
pub use solution::Solution;
pub use validate::ValidationError;
