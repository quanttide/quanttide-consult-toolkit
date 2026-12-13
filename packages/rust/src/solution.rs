//! 方案模型（Solution）——咨询管理领域的一等对象。
//!
//! 一个文件夹是一份方案，文件夹里的条目是它的子方案。`id` 是全局唯一标识（UUID），
//! `name` 是方案名：顶层用目录名，子方案用 `{parent}-{child}`；`parent` 指回父方案。
//! 正文是 Markdown，按 需求 → 意图 → 方案 → 验收 四段组织。

/// 一个咨询解决方案：全局标识、方案名、父方案、标题、一句话描述与 Markdown 正文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    /// 全局唯一标识，UUID。
    pub id: String,
    /// 本方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}`。
    pub name: String,
    /// 父方案；顶层方案为 `None`。
    pub parent: Option<String>,
    /// 方案标题。
    pub title: String,
    /// 一句话摘要。
    pub description: String,
    /// Markdown 正文：需求、意图、方案、验收四段。
    pub content: String,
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

    /// 必填字段是否齐备：id / name / title / content；id 必须是 UUID，子方案名必须带 `{parent}-` 前缀。
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.id.is_empty() {
            return Err("id is required");
        }
        if !is_uuid(&self.id) {
            return Err("id must be a UUID");
        }
        if self.name.is_empty() {
            return Err("name is required");
        }
        if self.title.is_empty() {
            return Err("title is required");
        }
        if self.content.is_empty() {
            return Err("content is required");
        }
        if let Some(parent) = &self.parent
            && !parent.is_empty()
            && !self.name.starts_with(&format!("{parent}-"))
        {
            return Err("name must start with parent + \"-\"");
        }
        Ok(())
    }

    /// 验收标准原文，顺序与正文一致。
    pub fn criteria(&self) -> Vec<&str> {
        criteria(&self.content)
    }
}

/// UUID 形状：8-4-4-4-12 位十六进制。
fn is_uuid(value: &str) -> bool {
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

/// 从正文里取出验收标准原文，顺序与正文一致。
///
/// 验收标准不单独存字段——它住在正文“验收”段的任务列表条目里（`- [ ] 原文`），
/// 所以标准改了原文，按旧原文落下的判定不再计数。
pub fn criteria(content: &str) -> Vec<&str> {
    content
        .lines()
        .filter_map(|line| {
            let bullet = line
                .trim_start()
                .strip_prefix("- ")
                .or_else(|| line.trim_start().strip_prefix("* "))
                .or_else(|| line.trim_start().strip_prefix("+ "))?;
            let text = bullet
                .strip_prefix("[ ] ")
                .or_else(|| bullet.strip_prefix("[x] "))
                .or_else(|| bullet.strip_prefix("[X] "))?
                .trim_end();
            (!text.is_empty()).then_some(text)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn child_solution_carries_parent() {
        let solution = Solution::new(
            ID,
            "devops-engineering-lifecycle-delivery",
            "工程生命周期交付",
            "把一个工程从规划到监控按阶段逐项交付。",
            "## 验收\n\n- [ ] 换人能只照手册跑通。\n",
        )
        .with_parent("devops-engineering");

        assert_eq!(solution.validate(), Ok(()));
        assert_eq!(solution.criteria(), vec!["换人能只照手册跑通。"]);
    }

    #[test]
    fn top_level_solution_has_no_parent() {
        let solution = Solution::new(ID, "devops-engineering", "工程交付", "", "## 方案\n");

        assert_eq!(solution.parent, None);
        assert_eq!(solution.validate(), Ok(()));
    }

    #[test]
    fn validate_requires_fields_uuid_and_prefix() {
        assert_eq!(
            Solution::new("", "方案", "标题", "", "正文").validate(),
            Err("id is required")
        );
        assert_eq!(
            Solution::new("not-a-uuid", "方案", "标题", "", "正文").validate(),
            Err("id must be a UUID")
        );
        assert_eq!(
            Solution::new(ID, "", "标题", "", "正文").validate(),
            Err("name is required")
        );
        assert_eq!(
            Solution::new(ID, "缺标题", "", "", "正文").validate(),
            Err("title is required")
        );
        assert_eq!(
            Solution::new(ID, "缺正文", "标题", "", "").validate(),
            Err("content is required")
        );
        assert_eq!(
            Solution::new(ID, "lifecycle-delivery", "标题", "", "正文")
                .with_parent("devops-engineering")
                .validate(),
            Err("name must start with parent + \"-\"")
        );
    }

    #[test]
    fn criteria_takes_task_items_only() {
        let content = "## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n";

        assert_eq!(
            criteria(content),
            vec!["读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"]
        );
    }
}
