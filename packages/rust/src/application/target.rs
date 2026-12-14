//! 目标定位的值对象：纯数据，分类在 [`Target::parse`]，查询在 [`resolve`]。

use crate::domain::validate::is_uuid;

/// 命令行目标：UUID 形状按 id，其余按 name。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// UUID 形状的目标，按 id 查。
    Id(String),
    /// 其余目标，按 name 查。
    Name(String),
}

impl Target {
    /// 只负责分类：UUID 形状归 `Id`，其余归 `Name`；不查询、不判断存在性。
    ///
    /// UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `validate` 共用一份实现。
    pub fn parse(value: &str) -> Self {
        if is_uuid(value) {
            Self::Id(value.to_string())
        } else {
            Self::Name(value.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_shapes_become_ids() {
        let value = "75439bbd-6949-40b3-955c-c9ded90be30c";

        assert_eq!(Target::parse(value), Target::Id(value.to_string()));
    }

    #[test]
    fn everything_else_becomes_names() {
        assert_eq!(
            Target::parse("devops-engineering"),
            Target::Name("devops-engineering".to_string())
        );
        // 32 位连体不是 UUID 形状
        assert_eq!(
            Target::parse("75439bbd694940b3955cc9ded90be30c"),
            Target::Name("75439bbd694940b3955cc9ded90be30c".to_string())
        );
        assert_eq!(Target::parse(""), Target::Name(String::new()));
    }
}
