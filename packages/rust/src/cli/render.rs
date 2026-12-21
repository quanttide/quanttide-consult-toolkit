//! 渲染纯函数：吃结构化数据、返回 `String`，不直接打印。

use crate::domain::{Consultation, Solution};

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

/// 咨询清单：计数行加缩进行，标状态、提问人、关联方案与是否阻塞。
pub fn render_consultation_list(consultations: &[Consultation], source: &str) -> String {
    let mut out = format!("{} 条咨询（{}）", consultations.len(), source);
    for item in consultations {
        let mut line = format!("\n  [{}] {}", item.status.label(), item.question);
        if !item.owner.is_empty() {
            line.push_str(&format!(" — {}", item.owner));
        }
        if !item.solution.is_empty() {
            line.push_str(&format!(" · 方案 {}", item.solution));
        }
        if item.urgent {
            line.push_str("（阻塞工作）");
        }
        out.push_str(&line);
    }
    out
}

/// 单条咨询单：字段块加勾选与反馈条目。
pub fn render_consultation(item: &Consultation) -> String {
    let mut out = format!(
        "id:          {}\nquestion:    {}\nhope:        {}\nbackground:  {}\nstatus:      {}（{}）\nowner:       {}\nurgent:      {}",
        item.id,
        item.question,
        item.hope,
        item.background,
        item.status.as_str(),
        item.status.label(),
        item.owner,
        item.urgent
    );
    if !item.solution.is_empty() {
        out.push_str(&format!("\nsolution:    {}", item.solution));
    }
    if !item.reply.is_empty() {
        out.push_str(&format!("\nreply:       {}", item.reply));
    }
    if !item.checks.is_empty() {
        let checked = item.checks.iter().filter(|done| **done).count();
        out.push_str(&format!("\nchecks:      {}/{}", checked, item.checks.len()));
        for (index, done) in item.checks.iter().enumerate() {
            out.push_str(&format!(
                "\n  [{}] 第 {} 步",
                if *done { "x" } else { " " },
                index + 1
            ));
        }
    }
    if !item.delivery.is_empty() {
        out.push_str(&format!("\ndelivery:    {}", item.delivery));
    }
    if !item.feedback.is_empty() {
        out.push_str("\nfeedback:");
        for feedback in &item.feedback {
            let result = if feedback.result.is_empty() {
                "未知结果"
            } else {
                feedback.result.as_str()
            };
            out.push_str(&format!("\n  - {result}"));
            if !feedback.author.is_empty() {
                out.push_str(&format!(" · {}", feedback.author));
            }
            if !feedback.note.is_empty() {
                out.push_str(&format!("：{}", feedback.note));
            }
            if !feedback.proof.is_empty() {
                out.push_str(&format!("（证据：{}）", feedback.proof));
            }
        }
    }
    out
}

/// 咨询写入回执一行：动词 + 问题 + id 与当前状态。
pub fn render_consultation_receipt(action: &str, item: &Consultation) -> String {
    let verb = match action {
        "create" => "已新建",
        "reply" => "已答复",
        "adopt" => "已采用方案",
        "check" => "已更新勾选",
        "deliver" => "已提交交付物",
        "feedback" => "已提交反馈",
        "delete" => "已删除",
        other => other,
    };
    format!(
        "{verb} {}（{}，{}）",
        item.question,
        item.id,
        item.status.label()
    )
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
