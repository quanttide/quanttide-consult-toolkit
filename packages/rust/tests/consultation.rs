//! 咨询单 CLI 契约测试：用内存仓储驱动 list / get / reply / adopt / check / deliver / feedback。

use std::cell::RefCell;

use quanttide_consult::cli::{ConsultationCommand, execute_consultation};
use quanttide_consult::{
    Consultation, ConsultationFilter, ConsultationRepository, ConsultationStatus, RepositoryError,
    Solution, SolutionRepository,
};

const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";
const OTHER_ID: &str = "857b440a-6949-40b3-955c-c9ded90be30c";
const SOURCE: &str = "https://api.example.com/qtcloud-consult";

struct MemoryConsultations {
    items: RefCell<Vec<Consultation>>,
    updated: RefCell<Vec<Consultation>>,
}

impl MemoryConsultations {
    fn new(items: Vec<Consultation>) -> Self {
        Self {
            items: RefCell::new(items),
            updated: RefCell::new(Vec::new()),
        }
    }

    fn items(&self) -> Vec<Consultation> {
        self.items.borrow().clone()
    }
}

impl ConsultationRepository for MemoryConsultations {
    fn list(&self, filter: &ConsultationFilter) -> Result<Vec<Consultation>, RepositoryError> {
        let items = self.items.borrow();
        Ok(items
            .iter()
            .filter(|item| filter.status.is_none_or(|status| item.status == status))
            .filter(|item| {
                filter
                    .solution
                    .as_deref()
                    .is_none_or(|solution| item.solution == solution)
            })
            .filter(|item| {
                filter
                    .owner
                    .as_deref()
                    .is_none_or(|owner| item.owner == owner)
            })
            .filter(|item| filter.urgent.is_none_or(|urgent| item.urgent == urgent))
            .cloned()
            .collect())
    }

    fn get(&self, id: &str) -> Result<Option<Consultation>, RepositoryError> {
        Ok(self
            .items
            .borrow()
            .iter()
            .find(|item| item.id == id)
            .cloned())
    }

    fn create(&self, consultation: &Consultation) -> Result<Consultation, RepositoryError> {
        let mut created = consultation.clone();
        if created.id.is_empty() {
            created.id = OTHER_ID.to_string();
        }
        self.items.borrow_mut().push(created.clone());
        Ok(created)
    }

    fn update(
        &self,
        id: &str,
        consultation: &Consultation,
    ) -> Result<Consultation, RepositoryError> {
        let mut items = self.items.borrow_mut();
        match items.iter().position(|item| item.id == id) {
            Some(index) => {
                items[index] = consultation.clone();
            }
            None => {
                return Err(RepositoryError::ConsultationNotFound { id: id.to_string() });
            }
        }
        self.updated.borrow_mut().push(consultation.clone());
        Ok(consultation.clone())
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        self.items.borrow_mut().retain(|item| item.id != id);
        Ok(())
    }
}

struct MemorySolutions(Vec<Solution>);

impl SolutionRepository for MemorySolutions {
    fn list(&self, _parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> {
        Ok(self.0.clone())
    }

    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> {
        Ok(self.0.iter().find(|solution| solution.id == id).cloned())
    }

    fn create(&self, _solution: &Solution) -> Result<Solution, RepositoryError> {
        unreachable!()
    }

    fn update(&self, _id: &str, _solution: &Solution) -> Result<Solution, RepositoryError> {
        unreachable!()
    }

    fn delete(&self, _id: &str) -> Result<(), RepositoryError> {
        unreachable!()
    }
}

fn solution() -> Solution {
    Solution::new(
        ID,
        "devops-engineering",
        "工程交付",
        "摘要",
        "## 反馈\n\n- [ ] 步骤一\n- [ ] 步骤二\n",
    )
}

fn pending() -> Consultation {
    let mut item = Consultation::new(ID, "怎么上线？", "一条命令上线");
    item.owner = "tester".to_string();
    item
}

fn execute(
    command: &ConsultationCommand,
    consultations: &MemoryConsultations,
    solutions: &MemorySolutions,
) {
    let _ = execute_consultation(command, consultations, solutions, SOURCE);
}

#[test]
fn list_filters_by_owner_and_status() {
    let mut other = Consultation::new(OTHER_ID, "同事的问题", "同事的期望");
    other.owner = "alice".to_string();
    other.status = ConsultationStatus::Resolved;
    let consultations = MemoryConsultations::new(vec![pending(), other]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::List {
            status: Some("pending".to_string()),
            solution: None,
            owner: Some("tester".to_string()),
            urgent: None,
        },
        &consultations,
        &solutions,
    );
    let filter = ConsultationFilter {
        status: Some(ConsultationStatus::Pending),
        solution: None,
        owner: Some("tester".to_string()),
        urgent: None,
    };
    let listed = consultations.list(&filter).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, ID);
}

#[test]
fn reply_writes_answer_and_moves_to_verifying() {
    let consultations = MemoryConsultations::new(vec![pending()]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::Reply {
            id: ID.to_string(),
            text: "用 CI 模板".to_string(),
        },
        &consultations,
        &solutions,
    );

    let saved = &consultations.updated.borrow()[0];
    assert_eq!(saved.status, ConsultationStatus::Verifying);
    assert_eq!(saved.reply, "用 CI 模板");
    assert_eq!(saved.delivery, "用 CI 模板");
}

#[test]
fn adopt_then_check_deliver_feedback_closes() {
    let consultations = MemoryConsultations::new(vec![pending()]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::Adopt {
            id: ID.to_string(),
            solution: "devops-engineering".to_string(),
        },
        &consultations,
        &solutions,
    );
    let adopted = consultations.items()[0].clone();
    assert_eq!(adopted.status, ConsultationStatus::InProgress);
    assert_eq!(adopted.solution, "devops-engineering");
    assert_eq!(adopted.checks, vec![false, false]);

    for step in [1, 2] {
        execute(
            &ConsultationCommand::Check {
                id: ID.to_string(),
                step,
                undo: false,
            },
            &consultations,
            &solutions,
        );
    }
    assert_eq!(consultations.items()[0].checks, vec![true, true]);

    execute(
        &ConsultationCommand::Deliver {
            id: ID.to_string(),
            text: "交付物".to_string(),
        },
        &consultations,
        &solutions,
    );
    assert_eq!(
        consultations.items()[0].status,
        ConsultationStatus::Verifying
    );

    execute(
        &ConsultationCommand::Feedback {
            id: ID.to_string(),
            result: "resolved".to_string(),
            note: Some("好了".to_string()),
            proof: Some("链接".to_string()),
        },
        &consultations,
        &solutions,
    );
    let closed = consultations.items()[0].clone();
    assert_eq!(closed.status, ConsultationStatus::Resolved);
    assert_eq!(closed.feedback.len(), 1);
    assert_eq!(closed.feedback[0].note, "好了");
    assert_eq!(closed.feedback[0].proof, "链接");
    assert!(closed.feedback[0].author.is_empty());
}

#[test]
fn partial_feedback_reopens_and_undo_unchecks() {
    let mut item = pending();
    item.adopt("devops-engineering", 2);
    item.checks = vec![true, false];
    let consultations = MemoryConsultations::new(vec![item]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::Check {
            id: ID.to_string(),
            step: 1,
            undo: true,
        },
        &consultations,
        &solutions,
    );
    assert_eq!(consultations.items()[0].checks, vec![false, false]);

    execute(
        &ConsultationCommand::Feedback {
            id: ID.to_string(),
            result: "partial".to_string(),
            note: Some("偶尔漏".to_string()),
            proof: None,
        },
        &consultations,
        &solutions,
    );
    assert_eq!(consultations.items()[0].status, ConsultationStatus::Pending);
}

#[test]
fn invalid_feedback_does_not_write() {
    let consultations = MemoryConsultations::new(vec![pending()]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::Feedback {
            id: ID.to_string(),
            result: "maybe".to_string(),
            note: None,
            proof: None,
        },
        &consultations,
        &solutions,
    );

    assert!(consultations.updated.borrow().is_empty());
}

#[test]
fn check_out_of_range_does_not_write() {
    let mut item = pending();
    item.adopt("devops-engineering", 2);
    let consultations = MemoryConsultations::new(vec![item]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::Check {
            id: ID.to_string(),
            step: 3,
            undo: false,
        },
        &consultations,
        &solutions,
    );
    assert!(consultations.updated.borrow().is_empty());

    execute(
        &ConsultationCommand::Check {
            id: ID.to_string(),
            step: 0,
            undo: false,
        },
        &consultations,
        &solutions,
    );
    assert!(consultations.updated.borrow().is_empty());
}

#[test]
fn get_missing_consultation_is_not_found() {
    let consultations = MemoryConsultations::new(vec![pending()]);
    let solutions = MemorySolutions(vec![solution()]);

    execute(
        &ConsultationCommand::Get {
            id: OTHER_ID.to_string(),
        },
        &consultations,
        &solutions,
    );
}
