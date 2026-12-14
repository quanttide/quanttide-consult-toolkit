//! Application 层契约测试：用一个内存仓储驱动 `resolve` 的定位规则与错误转换。
//! 本文件在 crate 外实现 `SolutionRepository`，本身就是“外部应用能实现这个 Port”的证明。

use quanttide_consult::application::RepositoryError;
use quanttide_consult::{ApplicationError, Solution, SolutionRepository, Target, resolve};

const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";
const OTHER_ID: &str = "857b440a-6949-40b3-955c-c9ded90be30c";

/// 内存仓储：契约测试的假实现。
struct Memory {
    solutions: Vec<Solution>,
    fail_with: Option<RepositoryError>,
}

impl Memory {
    fn new(solutions: Vec<Solution>) -> Self {
        Self {
            solutions,
            fail_with: None,
        }
    }

    fn failing(error: RepositoryError) -> Self {
        Self {
            solutions: Vec::new(),
            fail_with: Some(error),
        }
    }

    fn solution(name: &str) -> Solution {
        Solution::new(ID, name, "标题", "", "## 方案\n")
    }
}

impl SolutionRepository for Memory {
    fn list(&self, _parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> {
        match &self.fail_with {
            Some(error) => Err(error.clone()),
            None => Ok(self.solutions.clone()),
        }
    }

    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> {
        match &self.fail_with {
            Some(error) => Err(error.clone()),
            None => Ok(self.solutions.iter().find(|s| s.id == id).cloned()),
        }
    }

    fn create(&self, _solution: &Solution) -> Result<Solution, RepositoryError> {
        unreachable!("契约测试不触达 create")
    }

    fn update(&self, _id: &str, _solution: &Solution) -> Result<Solution, RepositoryError> {
        unreachable!("契约测试不触达 update")
    }

    fn delete(&self, _id: &str) -> Result<(), RepositoryError> {
        unreachable!("契约测试不触达 delete")
    }
}

fn err_of(result: Result<Solution, ApplicationError>) -> ApplicationError {
    result.expect_err("应当失败")
}

#[test]
fn id_target_hits_get_and_missing_becomes_not_found() {
    let repo = Memory::new(vec![Memory::solution("devops-engineering")]);

    let found = resolve(&repo, &Target::parse(ID)).expect("应当找到");
    assert_eq!(found.name, "devops-engineering");

    let error = err_of(resolve(&repo, &Target::parse(OTHER_ID)));
    assert_eq!(
        error,
        ApplicationError::NotFound {
            target: OTHER_ID.to_string(),
        }
    );
}

#[test]
fn unique_name_resolves() {
    let repo = Memory::new(vec![
        Memory::solution("devops-engineering"),
        Memory::solution("vibe-coding"),
    ]);

    let found = resolve(&repo, &Target::parse("vibe-coding")).expect("应当找到");
    assert_eq!(found.name, "vibe-coding");
}

#[test]
fn missing_name_is_not_found() {
    let repo = Memory::new(vec![Memory::solution("devops-engineering")]);

    let error = err_of(resolve(&repo, &Target::parse("vibe-coding")));
    assert_eq!(
        error,
        ApplicationError::NotFound {
            target: "vibe-coding".to_string(),
        }
    );
}

#[test]
fn ambiguous_name_reports_count() {
    let repo = Memory::new(vec![
        Memory::solution("vibe-coding"),
        Memory::solution("vibe-coding"),
    ]);

    let error = err_of(resolve(&repo, &Target::parse("vibe-coding")));
    assert_eq!(
        error,
        ApplicationError::Ambiguous {
            name: "vibe-coding".to_string(),
            count: 2,
        }
    );
}

#[test]
fn repository_errors_wrap_into_application_error() {
    let repo = Memory::failing(RepositoryError::Rejected {
        status: Some(502),
        message: "身份云不可用".to_string(),
    });
    let error = err_of(resolve(&repo, &Target::parse("vibe-coding")));
    assert_eq!(
        error,
        ApplicationError::Repository(RepositoryError::Rejected {
            status: Some(502),
            message: "身份云不可用".to_string(),
        })
    );

    let repo = Memory::failing(RepositoryError::Unavailable {
        message: "超时".to_string(),
    });
    let error = err_of(resolve(&repo, &Target::parse("vibe-coding")));
    assert!(matches!(
        error,
        ApplicationError::Repository(RepositoryError::Unavailable { .. })
    ));
}
