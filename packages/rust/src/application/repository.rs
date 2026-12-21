//! 方案存取的 Port：库定义、应用实现、库调用，模仿一个方案集合。

use std::fmt;

use crate::domain::Solution;

/// 仓储 Port 的错误：实现方用它报告存取失败，SDK 负责转成 [`ApplicationError`]。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    /// 目标不存在；`get` 不用它（用 `Ok(None)`），`delete` 与 `update` 用它。
    NotFound {
        /// 找不到的方案 id。
        id: String,
    },
    /// 找不到的咨询单 id。
    ConsultationNotFound {
        /// 找不到的咨询单 id。
        id: String,
    },
    /// 仓储端拒绝了一次已通过本地校验的操作；`status` 是可选的底层诊断信息，
    /// SDK 不解读状态码、不依赖 HTTP。
    Rejected {
        status: Option<u16>,
        message: String,
    },
    /// 连不上仓储端或响应读不了。
    Unavailable { message: String },
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { id } => write!(f, "没有方案：{id}"),
            Self::ConsultationNotFound { id } => write!(f, "没有咨询：{id}"),
            Self::Rejected {
                status: Some(status),
                message,
            } => write!(f, "服务端回了 {status}：{message}"),
            Self::Rejected {
                status: None,
                message,
            } => write!(f, "服务端拒绝：{message}"),
            Self::Unavailable { message } => write!(f, "连不上服务端：{message}"),
        }
    }
}

/// 方案存取的 Port：五个方法只做存取，不掺业务规则。
///
/// 校验由 SDK 在调用前完成，实现里不要重做一遍。`update` 是替换语义：
/// 不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，id 以入参为准。
pub trait SolutionRepository {
    /// 列方案；`parent` 给了就精确过滤。
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError>;

    /// 按 id 取方案；不存在回 `Ok(None)`，“读不到”不伪装成“没有”。
    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError>;

    /// 新建方案；id 可空，缺省由存储端生成。
    fn create(&self, solution: &Solution) -> Result<Solution, RepositoryError>;

    /// 整条替换；id 以入参为准。
    fn update(&self, id: &str, solution: &Solution) -> Result<Solution, RepositoryError>;

    /// 删除方案；只删这一条。
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_renders_status_when_present() {
        let error = RepositoryError::Rejected {
            status: Some(409),
            message: "id 已存在".to_string(),
        };

        assert_eq!(error.to_string(), "服务端回了 409：id 已存在");
    }

    #[test]
    fn rejected_renders_message_only_without_status() {
        let error = RepositoryError::Rejected {
            status: None,
            message: "字段不全".to_string(),
        };

        assert_eq!(error.to_string(), "服务端拒绝：字段不全");
    }

    #[test]
    fn not_found_and_unavailable_render() {
        assert_eq!(
            RepositoryError::NotFound {
                id: "x".to_string()
            }
            .to_string(),
            "没有方案：x"
        );
        assert_eq!(
            RepositoryError::Unavailable {
                message: "超时".to_string()
            }
            .to_string(),
            "连不上服务端：超时"
        );
    }
}
