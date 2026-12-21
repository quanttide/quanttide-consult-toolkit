//! 应用层错误：CLI 层唯一要处理的错误类型。

use std::fmt;

use super::repository::RepositoryError;
use crate::domain::validate::ValidationError;

/// 应用层错误：定位失败、名称撞车、仓储透传与领域校验。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplicationError {
    /// 定位不到方案。
    NotFound {
        /// 定位用的目标：id 或 name。
        target: String,
    },
    /// 定位不到咨询单。
    ConsultationNotFound {
        /// 定位用的咨询单 id。
        target: String,
    },
    /// 名称撞了多条。
    Ambiguous { name: String, count: usize },
    /// 仓储错误透传。
    Repository(RepositoryError),
    /// 进仓储前领域校验失败。
    Validation(ValidationError),
}

impl From<RepositoryError> for ApplicationError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound { id } => Self::NotFound { target: id },
            RepositoryError::ConsultationNotFound { id } => {
                Self::ConsultationNotFound { target: id }
            }
            error => Self::Repository(error),
        }
    }
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { target } => write!(f, "没有方案：{target}"),
            Self::ConsultationNotFound { target } => write!(f, "没有咨询：{target}"),
            Self::Ambiguous { name, count } => {
                write!(f, "name「{name}」对上 {count} 条方案，改用 id")
            }
            Self::Repository(error) => write!(f, "{error}"),
            Self::Validation(error) => write!(f, "方案不合规：{error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_not_found_converts_directly() {
        let error: ApplicationError = RepositoryError::NotFound {
            id: "x".to_string(),
        }
        .into();

        assert_eq!(
            error,
            ApplicationError::NotFound {
                target: "x".to_string()
            }
        );
    }

    #[test]
    fn rejected_and_unavailable_wrap_into_repository() {
        let error: ApplicationError = RepositoryError::Rejected {
            status: Some(502),
            message: "身份云不可用".to_string(),
        }
        .into();
        assert_eq!(
            error,
            ApplicationError::Repository(RepositoryError::Rejected {
                status: Some(502),
                message: "身份云不可用".to_string(),
            })
        );

        let error: ApplicationError = RepositoryError::Unavailable {
            message: "超时".to_string(),
        }
        .into();
        assert!(matches!(
            error,
            ApplicationError::Repository(RepositoryError::Unavailable { .. })
        ));
    }

    #[test]
    fn messages_render() {
        assert_eq!(
            ApplicationError::NotFound {
                target: "vibe-coding".to_string()
            }
            .to_string(),
            "没有方案：vibe-coding"
        );
        assert_eq!(
            ApplicationError::Ambiguous {
                name: "devops-engineering".to_string(),
                count: 3,
            }
            .to_string(),
            "name「devops-engineering」对上 3 条方案，改用 id"
        );
    }
}
