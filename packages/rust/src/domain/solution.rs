//! 方案模型（Solution）——咨询管理领域的一等对象。
//!
//! 一个文件夹是一份方案，文件夹里的条目是它的子方案。`id` 是全局唯一标识（UUID），
//! `name` 是方案名：顶层用目录名，子方案用 `{parent}-{child}`；`parent` 指回父方案。
//! 正文是 Markdown，按 困境 → 原因 → 处方 → 反馈 四段组织。

/// 一个咨询解决方案：全局标识、方案名、父方案、标题、一句话描述与 Markdown 正文。
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    /// 全局唯一标识，UUID。
    #[cfg_attr(feature = "serde", serde(default))]
    pub id: String,
    /// 本方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}`。
    #[cfg_attr(feature = "serde", serde(default))]
    pub name: String,
    /// 父方案；顶层方案为 `None`。
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "deserialize_parent"
        )
    )]
    pub parent: Option<String>,
    /// 方案标题。
    #[cfg_attr(feature = "serde", serde(default))]
    pub title: String,
    /// 一句话摘要。
    #[cfg_attr(feature = "serde", serde(default))]
    pub description: String,
    /// Markdown 正文：困境、原因、处方、反馈四段。
    #[cfg_attr(feature = "serde", serde(default))]
    pub content: String,
}

#[cfg(feature = "serde")]
fn deserialize_parent<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let parent = <Option<String> as serde::Deserialize>::deserialize(deserializer)?;
    Ok(parent.filter(|value| !value.is_empty()))
}

impl Solution {
    /// 构造一份没有父方案的方案。
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            parent: None,
            title: title.into(),
            description: description.into(),
            content: content.into(),
        }
    }

    /// 指定父方案。
    pub fn with_parent(mut self, parent: impl Into<String>) -> Self {
        self.parent = Some(parent.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn new_fills_fields_without_parent() {
        let solution = Solution::new(
            ID,
            "devops-engineering",
            "工程交付",
            "把工程从规划到监控按阶段逐项交付。",
            "## 方案\n",
        );

        assert_eq!(solution.parent, None);
        assert_eq!(solution.title, "工程交付");
    }

    #[test]
    fn with_parent_sets_parent() {
        let solution = Solution::new(ID, "a-b", "", "", "").with_parent("a");

        assert_eq!(solution.parent.as_deref(), Some("a"));
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn serializes_and_omits_absent_parent() {
        let solution = Solution::new(ID, "devops-engineering", "工程交付", "摘要", "## 方案\n");
        let value = serde_json::to_value(&solution).unwrap();

        assert_eq!(value["id"], ID);
        assert_eq!(value["name"], "devops-engineering");
        assert!(value.get("parent").is_none());
    }

    #[test]
    fn roundtrips_with_parent() {
        let solution = Solution::new(ID, "a-b", "子方案", "摘要", "## 方案\n").with_parent("a");
        let raw = serde_json::to_string(&solution).unwrap();
        let parsed: Solution = serde_json::from_str(&raw).unwrap();

        assert_eq!(parsed, solution);
        assert!(raw.contains(r#""parent":"a""#));
    }

    #[test]
    fn deserializes_missing_fields_and_blank_parent() {
        let solution: Solution =
            serde_json::from_str(r#"{"name":"vibe-coding","parent":""}"#).unwrap();

        assert_eq!(solution.id, "");
        assert_eq!(solution.name, "vibe-coding");
        assert_eq!(solution.parent, None);
        assert_eq!(solution.title, "");
        assert_eq!(solution.description, "");
        assert_eq!(solution.content, "");
    }
}
