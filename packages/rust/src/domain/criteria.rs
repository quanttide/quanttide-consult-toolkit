//! 验收标准提取：从正文“验收”段的任务列表条目里取原文。

use super::solution::Solution;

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
        let content = "## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n";

        assert_eq!(
            criteria(content),
            vec!["读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"]
        );
    }

    #[test]
    fn solution_criteria_reads_content() {
        let solution = Solution::new(
            ID,
            "devops-engineering-delivery",
            "交付",
            "",
            "## 验收\n\n- [ ] 换人能只照手册跑通。\n",
        );

        assert_eq!(solution.criteria(), vec!["换人能只照手册跑通。"]);
    }
}
