//! 咨询单模型（Consultation）——咨询与实施的一等对象。
//!
//! 一条咨询单同时承载问题、状态、关联方案、实施勾选、交付与反馈；
//! 字段口径与 provider 的 `Consultation` 一致。状态四态：
//! `pending`（待响应）→ `in_progress`（实施中）→ `verifying`（待验证）→ `resolved`（已解决）。

use super::validate::{ValidationError, is_uuid};

/// 咨询单的四个阶段，声明顺序即流转顺序。
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum ConsultationStatus {
    /// 待响应。
    #[default]
    Pending,
    /// 实施中。
    InProgress,
    /// 待验证。
    Verifying,
    /// 已解决。
    Resolved,
}

impl ConsultationStatus {
    /// 接口里的取值。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Verifying => "verifying",
            Self::Resolved => "resolved",
        }
    }

    /// 从接口取值还原；认不出的返回 `None`。
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "in_progress" => Some(Self::InProgress),
            "verifying" => Some(Self::Verifying),
            "resolved" => Some(Self::Resolved),
            _ => None,
        }
    }

    /// 给人看的状态名。
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "待响应",
            Self::InProgress => "实施中",
            Self::Verifying => "待验证",
            Self::Resolved => "已解决",
        }
    }
}

/// 一次实施反馈：问题解决到什么程度、有什么证据。
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConsultationFeedback {
    /// resolved / partial / unresolved。
    #[cfg_attr(feature = "serde", serde(default))]
    pub result: String,
    /// 试用前后有什么变化。
    #[cfg_attr(feature = "serde", serde(default))]
    pub note: String,
    /// 验证记录或链接。
    #[cfg_attr(feature = "serde", serde(default))]
    pub proof: String,
    /// 反馈人；服务端按调用方身份回填，客户端不填。
    #[cfg_attr(feature = "serde", serde(default))]
    pub author: String,
}

/// 反馈结果的三种取值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackResult {
    /// 已解决。
    Resolved,
    /// 部分解决。
    Partial,
    /// 未解决。
    Unresolved,
}

impl FeedbackResult {
    /// 从接口取值还原；认不出的返回 `None`。
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "resolved" => Some(Self::Resolved),
            "partial" => Some(Self::Partial),
            "unresolved" => Some(Self::Unresolved),
            _ => None,
        }
    }
}

/// 一条咨询单：问题本身 + 实施状态 + 交付与反馈。
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Consultation {
    /// 咨询标识，UUID。
    #[cfg_attr(feature = "serde", serde(default))]
    pub id: String,
    /// 卡在哪里。
    #[cfg_attr(feature = "serde", serde(default))]
    pub question: String,
    /// 希望有什么改善。
    #[cfg_attr(feature = "serde", serde(default))]
    pub hope: String,
    /// 补充背景或资料。
    #[cfg_attr(feature = "serde", serde(default))]
    pub background: String,
    /// 当前阶段。
    #[cfg_attr(feature = "serde", serde(default))]
    pub status: ConsultationStatus,
    /// 关联方案的 `name`；未关联为空串。
    #[cfg_attr(feature = "serde", serde(default))]
    pub solution: String,
    /// 提问人 / 负责人。
    #[cfg_attr(feature = "serde", serde(default))]
    pub owner: String,
    /// 是否阻塞当前工作。
    #[cfg_attr(feature = "serde", serde(default))]
    pub urgent: bool,
    /// 顾问直接答复。
    #[cfg_attr(feature = "serde", serde(default))]
    pub reply: String,
    /// 实施步骤勾选，按关联方案的步骤顺序。
    #[cfg_attr(feature = "serde", serde(default))]
    pub checks: Vec<bool>,
    /// 交付物说明或资料链接。
    #[cfg_attr(feature = "serde", serde(default))]
    pub delivery: String,
    /// 实施反馈列表。
    #[cfg_attr(feature = "serde", serde(default))]
    pub feedback: Vec<ConsultationFeedback>,
}

impl Consultation {
    /// 构造一条没有状态、没有关联方案的咨询。
    pub fn new(
        id: impl Into<String>,
        question: impl Into<String>,
        hope: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            question: question.into(),
            hope: hope.into(),
            ..Self::default()
        }
    }

    /// 必填字段是否齐备：id / question / hope；id 必须是 UUID。
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.id.is_empty() {
            return Err(ValidationError("id is required"));
        }
        if !is_uuid(&self.id) {
            return Err(ValidationError("id must be a UUID"));
        }
        self.validate_fields()
    }

    /// 新建前校验：id 可为空（缺省由存储端生成），非空时必须是 UUID，其余同 `validate`。
    pub fn validate_for_create(&self) -> Result<(), ValidationError> {
        if !self.id.is_empty() && !is_uuid(&self.id) {
            return Err(ValidationError("id must be a UUID"));
        }
        self.validate_fields()
    }

    fn validate_fields(&self) -> Result<(), ValidationError> {
        if self.question.trim().is_empty() {
            return Err(ValidationError("question is required"));
        }
        if self.hope.trim().is_empty() {
            return Err(ValidationError("hope is required"));
        }
        Ok(())
    }

    /// 直接答复：不关联方案，把答复写进交付物并进入待验证。
    pub fn reply_directly(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.status = ConsultationStatus::Verifying;
        self.solution.clear();
        self.reply = text.clone();
        self.delivery = text;
        self.checks.clear();
    }

    /// 采用方案并开始实施：关联方案、进入实施中、按步骤数初始化勾选。
    pub fn adopt(&mut self, solution: impl Into<String>, step_count: usize) {
        self.status = ConsultationStatus::InProgress;
        self.solution = solution.into();
        self.checks = vec![false; step_count];
        self.delivery.clear();
    }

    /// 勾选或取消第 `index` 步（0 起始）；按当前步骤数补齐勾选。
    pub fn set_step(
        &mut self,
        index: usize,
        done: bool,
        step_count: usize,
    ) -> Result<(), ValidationError> {
        if self.solution.is_empty() {
            return Err(ValidationError("consultation has no solution"));
        }
        if index >= step_count {
            return Err(ValidationError("step out of range"));
        }
        self.checks.resize(step_count, false);
        self.checks[index] = done;
        Ok(())
    }

    /// 提交交付物：进入待验证；有勾选时必须全部勾完。
    pub fn submit_delivery(&mut self, delivery: impl Into<String>) -> Result<(), ValidationError> {
        if self.checks.iter().any(|done| !done) {
            return Err(ValidationError("not all steps are checked"));
        }
        self.status = ConsultationStatus::Verifying;
        self.delivery = delivery.into();
        Ok(())
    }

    /// 追加一次反馈：已解决进入已解决；部分解决或未解决退回待响应。
    pub fn submit_feedback(
        &mut self,
        feedback: ConsultationFeedback,
    ) -> Result<(), ValidationError> {
        let outcome = FeedbackResult::parse(&feedback.result).ok_or(ValidationError(
            "result must be resolved / partial / unresolved",
        ))?;
        self.status = if outcome == FeedbackResult::Resolved {
            ConsultationStatus::Resolved
        } else {
            ConsultationStatus::Pending
        };
        self.feedback.push(feedback);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn status_roundtrips_wire_names() {
        for status in [
            ConsultationStatus::Pending,
            ConsultationStatus::InProgress,
            ConsultationStatus::Verifying,
            ConsultationStatus::Resolved,
        ] {
            assert_eq!(ConsultationStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(ConsultationStatus::parse("flying"), None);
        assert_eq!(ConsultationStatus::default(), ConsultationStatus::Pending);
    }

    #[test]
    fn validate_checks_question_hope_and_id() {
        assert_eq!(
            Consultation::new(ID, "怎么上线？", "一条命令上线").validate(),
            Ok(())
        );
        assert_eq!(
            Consultation::new("", "怎么上线？", "一条命令上线").validate(),
            Err(ValidationError("id is required"))
        );
        assert_eq!(
            Consultation::new("not-a-uuid", "怎么上线？", "一条命令上线").validate(),
            Err(ValidationError("id must be a UUID"))
        );
        assert_eq!(
            Consultation::new(ID, " ", "一条命令上线").validate(),
            Err(ValidationError("question is required"))
        );
        assert_eq!(
            Consultation::new(ID, "怎么上线？", "").validate(),
            Err(ValidationError("hope is required"))
        );
    }

    #[test]
    fn validate_for_create_allows_missing_id() {
        assert_eq!(
            Consultation::new("", "怎么上线？", "一条命令上线").validate_for_create(),
            Ok(())
        );
        assert_eq!(
            Consultation::new("bad", "怎么上线？", "一条命令上线").validate_for_create(),
            Err(ValidationError("id must be a UUID"))
        );
    }

    #[test]
    fn reply_directly_moves_to_verifying() {
        let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        item.reply_directly("用 CI 模板");

        assert_eq!(item.status, ConsultationStatus::Verifying);
        assert_eq!(item.reply, "用 CI 模板");
        assert_eq!(item.delivery, "用 CI 模板");
        assert!(item.solution.is_empty());
        assert!(item.checks.is_empty());
    }

    #[test]
    fn adopt_initializes_checks_from_step_count() {
        let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        item.adopt("devops-engineering", 3);

        assert_eq!(item.status, ConsultationStatus::InProgress);
        assert_eq!(item.solution, "devops-engineering");
        assert_eq!(item.checks, vec![false, false, false]);
    }

    #[test]
    fn set_step_and_deliver_require_all_checks() {
        let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        item.adopt("devops-engineering", 2);

        assert!(item.submit_delivery("还没勾完").is_err());
        assert!(item.set_step(2, true, 2).is_err());
        item.set_step(0, true, 2).unwrap();
        item.set_step(1, true, 2).unwrap();
        item.submit_delivery("交付物").unwrap();

        assert_eq!(item.status, ConsultationStatus::Verifying);
        assert_eq!(item.delivery, "交付物");
    }

    #[test]
    fn set_step_without_solution_is_rejected() {
        let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        assert_eq!(
            item.set_step(0, true, 1),
            Err(ValidationError("consultation has no solution"))
        );
    }

    #[test]
    fn feedback_resolved_closes_and_others_reopen() {
        let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        item.adopt("devops-engineering", 1);
        item.set_step(0, true, 1).unwrap();
        item.submit_delivery("交付物").unwrap();

        item.submit_feedback(ConsultationFeedback {
            result: "partial".to_string(),
            note: "偶尔漏".to_string(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(item.status, ConsultationStatus::Pending);
        assert_eq!(item.feedback.len(), 1);

        item.submit_feedback(ConsultationFeedback {
            result: "resolved".to_string(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(item.status, ConsultationStatus::Resolved);
        assert_eq!(item.feedback.len(), 2);

        assert!(
            item.submit_feedback(ConsultationFeedback::default())
                .is_err()
        );
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

    #[test]
    fn serializes_status_as_wire_name() {
        let item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        let value = serde_json::to_value(&item).unwrap();

        assert_eq!(value["id"], ID);
        assert_eq!(value["status"], "pending");
        assert_eq!(value["urgent"], false);
        assert_eq!(value["checks"], serde_json::json!([]));
        assert_eq!(value["feedback"], serde_json::json!([]));
    }

    #[test]
    fn roundtrips_with_checks_and_feedback() {
        let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
        item.adopt("devops-engineering", 2);
        item.set_step(0, true, 2).unwrap();
        item.checks = vec![true, false];
        item.owner = "tester".to_string();
        item.urgent = true;
        item.feedback.push(ConsultationFeedback {
            result: "partial".to_string(),
            note: "还行".to_string(),
            proof: "链接".to_string(),
            author: "tester".to_string(),
        });

        let raw = serde_json::to_string(&item).unwrap();
        let parsed: Consultation = serde_json::from_str(&raw).unwrap();

        assert_eq!(parsed, item);
        assert!(raw.contains(r#""status":"in_progress""#));
    }

    #[test]
    fn deserializes_missing_fields_with_defaults() {
        let item: Consultation =
            serde_json::from_str(r#"{"question":"怎么上线？","hope":"一条命令上线"}"#).unwrap();

        assert_eq!(item.id, "");
        assert_eq!(item.status, ConsultationStatus::Pending);
        assert!(item.checks.is_empty());
        assert!(item.feedback.is_empty());
    }
}
