//! 验收标准提取：从正文“反馈”段的任务列表条目里取原文。

use super::solution::Solution;

/// 从正文里取出验收标准原文，顺序与正文一致。
///
/// 只认二级标题 `## 反馈` 所属章节；章节到下一个同级或更高级标题（`#` 或 `##`）为止，
/// `###` 等更深标题及其条目仍属于反馈段。没有反馈章节时返回空列表。
/// 验收标准不单独存字段——它住在正文“反馈”段的任务列表条目里（`- [ ] 原文`），
/// 所以标准改了原文，按旧原文落下的判定不再计数。
pub fn criteria(content: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_feedback = false;
    for line in content.lines() {
        if let Some((level, title)) = parse_heading(line) {
            if level <= 2 {
                in_feedback = level == 2 && title == "反馈";
            }
            continue;
        }
        if !in_feedback {
            continue;
        }
        let trimmed = line.trim_start();
        let Some(rest) = trimmed
            .strip_prefix('-')
            .or_else(|| trimmed.strip_prefix('*'))
            .or_else(|| trimmed.strip_prefix('+'))
        else {
            continue;
        };
        if !(rest.starts_with(' ') || rest.starts_with('\t')) {
            continue;
        }
        let bullet = rest.trim_start();
        let Some(text) = bullet
            .strip_prefix("[ ]")
            .or_else(|| bullet.strip_prefix("[x]"))
            .or_else(|| bullet.strip_prefix("[X]"))
        else {
            continue;
        };
        if !(text.starts_with(' ') || text.starts_with('\t')) {
            continue;
        }
        let text = text.trim();
        if !text.is_empty() {
            out.push(text);
        }
    }
    out
}

fn parse_heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') {
        return None;
    }
    let level = trimmed.bytes().take_while(|byte| *byte == b'#').count();
    if level > 6 {
        return None;
    }
    let rest = &trimmed[level..];
    if !rest.is_empty() && !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    Some((level, rest.trim()))
}

impl Solution {
    /// 验收标准原文，顺序与正文一致。
    pub fn criteria(&self) -> Vec<&str> {
        criteria(&self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn criteria_takes_task_items_only() {
        let content = "## 反馈\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n";

        assert_eq!(
            criteria(content),
            vec!["读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"]
        );
    }

    #[test]
    fn criteria_scopes_to_feedback_section() {
        let content = "## 困境\n\n- [ ] 不算。\n\n## 反馈\n\n- [ ] 算。\n\n### 指标\n\n- [ ] 子标题里的也算。\n\n## 处方\n\n- [ ] 不算。\n";

        assert_eq!(criteria(content), vec!["算。", "子标题里的也算。"]);
    }

    #[test]
    fn criteria_ignores_non_feedback_heading_levels() {
        let content = "### 反馈\n\n- [ ] 不算。\n\n# 反馈\n\n- [ ] 也不算。\n";

        assert!(criteria(content).is_empty());
    }

    #[test]
    fn solution_criteria_reads_content() {
        let solution = Solution::new(
            ID,
            "devops-engineering-delivery",
            "交付",
            "",
            "## 反馈\n\n- [ ] 换人能只照手册跑通。\n",
        );

        assert_eq!(solution.criteria(), vec!["换人能只照手册跑通。"]);
    }
}
