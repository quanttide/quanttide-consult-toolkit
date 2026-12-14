//! 领域校验：必填、UUID、子方案名前缀。

use super::solution::Solution;

/// 领域校验失败：原因文案与校验规则一一对应。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError(pub &'static str);

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl Solution {
    /// 必填字段是否齐备：id / name / title / content；id 必须是 UUID，子方案名必须带 `{parent}-` 前缀。
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.id.is_empty() {
            return Err(ValidationError("id is required"));
        }
        if !is_uuid(&self.id) {
            return Err(ValidationError("id must be a UUID"));
        }
        self.validate_fields()
    }

    /// 新建前校验：id 可为空（缺省由存储端生成），非空时必须是 UUID，其余字段同 `validate`。
    pub fn validate_for_create(&self) -> Result<(), ValidationError> {
        if !self.id.is_empty() && !is_uuid(&self.id) {
            return Err(ValidationError("id must be a UUID"));
        }
        self.validate_fields()
    }

    fn validate_fields(&self) -> Result<(), ValidationError> {
        if self.name.is_empty() {
            return Err(ValidationError("name is required"));
        }
        if self.title.is_empty() {
            return Err(ValidationError("title is required"));
        }
        if self.content.is_empty() {
            return Err(ValidationError("content is required"));
        }
        if let Some(parent) = &self.parent
            && !parent.is_empty()
            && !self.name.starts_with(&format!("{parent}-"))
        {
            return Err(ValidationError("name must start with parent + \"-\""));
        }
        Ok(())
    }
}

/// UUID 形状：8-4-4-4-12 位十六进制。校验与定位（`Target::parse`）共用这一份规则。
pub(crate) fn is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (i, b) in bytes.iter().enumerate() {
        match i {
            8 | 13 | 18 | 23 => {
                if *b != b'-' {
                    return false;
                }
            }
            _ => {
                if !b.is_ascii_hexdigit() {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn valid_top_level_and_child_pass() {
        let top = Solution::new(ID, "devops-engineering", "工程交付", "", "## 方案\n");
        assert_eq!(top.validate(), Ok(()));

        let child = Solution::new(ID, "devops-engineering-delivery", "交付", "", "## 验收\n")
            .with_parent("devops-engineering");
        assert_eq!(child.validate(), Ok(()));
    }

    #[test]
    fn validate_requires_fields_uuid_and_prefix() {
        assert_eq!(
            Solution::new("", "方案", "标题", "", "正文").validate(),
            Err(ValidationError("id is required"))
        );
        assert_eq!(
            Solution::new("not-a-uuid", "方案", "标题", "", "正文").validate(),
            Err(ValidationError("id must be a UUID"))
        );
        assert_eq!(
            Solution::new(ID, "", "标题", "", "正文").validate(),
            Err(ValidationError("name is required"))
        );
        assert_eq!(
            Solution::new(ID, "缺标题", "", "", "正文").validate(),
            Err(ValidationError("title is required"))
        );
        assert_eq!(
            Solution::new(ID, "缺正文", "标题", "", "").validate(),
            Err(ValidationError("content is required"))
        );
        assert_eq!(
            Solution::new(ID, "lifecycle-delivery", "标题", "", "正文")
                .with_parent("devops-engineering")
                .validate(),
            Err(ValidationError("name must start with parent + \"-\""))
        );
    }

    #[test]
    fn validate_for_create_allows_missing_id_and_checks_other_rules() {
        let top = Solution::new("", "vibe-coding", "AI 编程", "", "## 方案\n");
        assert_eq!(top.validate_for_create(), Ok(()));

        let mut with_id = top.clone();
        with_id.id = ID.to_string();
        assert_eq!(with_id.validate_for_create(), Ok(()));

        let mut bad_id = top.clone();
        bad_id.id = "not-a-uuid".to_string();
        assert_eq!(
            bad_id.validate_for_create(),
            Err(ValidationError("id must be a UUID"))
        );

        let mut missing_title = top.clone();
        missing_title.title.clear();
        assert_eq!(
            missing_title.validate_for_create(),
            Err(ValidationError("title is required"))
        );
    }

    #[test]
    fn uuid_shape_follows_spec() {
        assert!(is_uuid("75439bbd-6949-40b3-955c-c9ded90be30c"));
        assert!(!is_uuid("75439bbd694940b3955cc9ded90be30c"));
        assert!(!is_uuid("75439bbd-6949-40b3-955c-c9ded90be30g"));
        assert!(!is_uuid(""));
    }
}
