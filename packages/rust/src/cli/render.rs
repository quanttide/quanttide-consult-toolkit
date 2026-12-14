//! 渲染纯函数：吃结构化数据、返回 `String`，不直接打印。

use crate::domain::Solution;

/// 清单：计数行加缩进行，子方案标出父方案。
pub fn render_list(solutions: &[Solution], source: &str) -> String {
    let mut out = format!("{} 条方案（{}）", solutions.len(), source);
    for solution in solutions {
        match &solution.parent {
            Some(parent) => out.push_str(&format!(
                "\n  {} — {}（子方案，父：{}）",
                solution.name, solution.title, parent
            )),
            None => out.push_str(&format!("\n  {} — {}", solution.name, solution.title)),
        }
    }
    out
}

/// 单条方案：`id:` 块加 Markdown 正文原文。
pub fn render_solution(solution: &Solution) -> String {
    let mut out = format!(
        "id:          {}\nname:        {}",
        solution.id, solution.name
    );
    if let Some(parent) = &solution.parent {
        out.push_str(&format!("\nparent:      {parent}"));
    }
    out.push_str(&format!(
        "\ntitle:       {}\ndescription: {}\n\n{}",
        solution.title, solution.description, solution.content
    ));
    out
}

/// 写入回执一行：`已新建` / `已替换` / `已删除`。
pub fn render_receipt(action: &str, solution: &Solution) -> String {
    let verb = match action {
        "create" => "已新建",
        "update" => "已替换",
        "delete" => "已删除",
        other => other,
    };
    format!("{verb} {}（{}）", solution.name, solution.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn renders_list_with_parent_marker() {
        let solutions = vec![
            Solution::new(ID, "devops-engineering", "工程交付", "", "## 方案\n"),
            Solution::new(ID, "devops-engineering-delivery", "交付", "", "## 方案\n")
                .with_parent("devops-engineering"),
        ];

        let out = render_list(&solutions, "https://api.quanttide.com/qtcloud-consult");
        assert!(out.contains("2 条方案（https://api.quanttide.com/qtcloud-consult）"));
        assert!(out.contains("  devops-engineering — 工程交付"));
        assert!(
            out.contains("  devops-engineering-delivery — 交付（子方案，父：devops-engineering）")
        );
    }

    #[test]
    fn renders_solution_block_and_receipt() {
        let solution = Solution::new(ID, "vibe-coding", "AI 编程", "摘要", "## 方案\n");
        let out = render_solution(&solution);
        assert!(out.contains(&format!("id:          {ID}")));
        assert!(out.contains("name:        vibe-coding"));
        assert!(!out.contains("parent:"));
        assert!(out.ends_with("## 方案\n"));
        assert_eq!(
            render_receipt("create", &solution),
            format!("已新建 vibe-coding（{ID}）")
        );
        assert_eq!(
            render_receipt("delete", &solution),
            format!("已删除 vibe-coding（{ID}）")
        );
    }
}
