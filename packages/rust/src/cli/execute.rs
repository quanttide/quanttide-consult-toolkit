//! CLI 执行入口：编排 Input、Application、Renderer、ExitCode 四段。

use std::fmt;
use std::process::ExitCode;

use super::command::SolutionCommand;
use super::input::read_solution;
use super::render::{render_list, render_receipt, render_solution};
use crate::application::{ApplicationError, RepositoryError, SolutionRepository, Target, resolve};
use crate::domain::{Solution, ValidationError};

#[derive(Debug)]
pub(crate) enum CliError {
    Application(ApplicationError),
    Input { path: String, reason: String },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Application(error) => write!(f, "{error}"),
            Self::Input { path, reason } => write!(f, "读方案文件失败：{path}：{reason}"),
        }
    }
}

impl From<ApplicationError> for CliError {
    fn from(error: ApplicationError) -> Self {
        Self::Application(error)
    }
}

impl From<RepositoryError> for CliError {
    fn from(error: RepositoryError) -> Self {
        Self::Application(ApplicationError::from(error))
    }
}

/// 执行 solution 命令：输出打到标准输出，错误打到标准错误，运行失败退出码 1。
pub fn execute(
    command: &SolutionCommand,
    repository: &dyn SolutionRepository,
    source: &str,
) -> ExitCode {
    match run(command, repository, source) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(
    command: &SolutionCommand,
    repository: &dyn SolutionRepository,
    source: &str,
) -> Result<(), CliError> {
    match command {
        SolutionCommand::List { parent } => {
            let mut list = repository.list(parent.as_deref())?;
            list.sort_by(|a, b| a.name.cmp(&b.name));
            if list.is_empty() {
                match parent {
                    Some(parent) => println!("没有 parent={parent} 的方案"),
                    None => println!("数据面上还没有方案"),
                }
                return Ok(());
            }
            println!("{}", render_list(&list, source));
            Ok(())
        }
        SolutionCommand::Get { target } => {
            let solution = resolve(repository, &Target::parse(target))?;
            println!("{}", render_solution(&solution));
            Ok(())
        }
        SolutionCommand::Create { file } => {
            let solution = read_solution(file)?;
            validate_new(&solution)?;
            let created = repository.create(&solution)?;
            println!("{}", render_receipt("create", &created));
            Ok(())
        }
        SolutionCommand::Update { target, file } => {
            let solution = read_solution(file)?;
            let existing = resolve(repository, &Target::parse(target))?;
            let solution = with_target_id(solution, &existing)?;
            let updated = repository.update(&existing.id, &solution)?;
            println!("{}", render_receipt("update", &updated));
            Ok(())
        }
        SolutionCommand::Delete { target } => {
            let existing = resolve(repository, &Target::parse(target))?;
            repository.delete(&existing.id)?;
            println!("{}", render_receipt("delete", &existing));
            Ok(())
        }
    }
}

/// 新建前校验：无 id 的输入由服务端生成 id，先把 id 补成合法 UUID 再走同一套领域校验。
fn validate_new(solution: &Solution) -> Result<(), CliError> {
    if solution.id.is_empty() {
        let mut probe = solution.clone();
        probe.id = "00000000-0000-4000-8000-000000000000".to_string();
        probe.validate().map_err(validation_error)
    } else {
        solution.validate().map_err(validation_error)
    }
}

/// 替换前按目标 id 对齐：文件 id 与目标一致才更新，不一致回校验错，缺 id 补目标 id。
fn with_target_id(mut solution: Solution, existing: &Solution) -> Result<Solution, CliError> {
    if !solution.id.is_empty() && solution.id != existing.id {
        return Err(validation_error(ValidationError(
            "文件里的 id 与目标不一致",
        )));
    }
    solution.id = existing.id.clone();
    solution.validate().map_err(validation_error)?;
    Ok(solution)
}

fn validation_error(error: ValidationError) -> CliError {
    CliError::Application(ApplicationError::Validation(error))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";
    const OTHER_ID: &str = "857b440a-6949-40b3-955c-c9ded90be30c";

    struct Memory {
        solutions: RefCell<Vec<Solution>>,
        created: RefCell<Vec<Solution>>,
        updated: RefCell<Vec<(String, Solution)>>,
        deleted: RefCell<Vec<String>>,
    }

    impl Memory {
        fn new(solutions: Vec<Solution>) -> Self {
            Self {
                solutions: RefCell::new(solutions),
                created: RefCell::new(Vec::new()),
                updated: RefCell::new(Vec::new()),
                deleted: RefCell::new(Vec::new()),
            }
        }
    }

    impl SolutionRepository for Memory {
        fn list(&self, _parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> {
            Ok(self.solutions.borrow().clone())
        }

        fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> {
            Ok(self
                .solutions
                .borrow()
                .iter()
                .find(|solution| solution.id == id)
                .cloned())
        }

        fn create(&self, solution: &Solution) -> Result<Solution, RepositoryError> {
            let mut created = solution.clone();
            if created.id.is_empty() {
                created.id = OTHER_ID.to_string();
            }
            self.solutions.borrow_mut().push(created.clone());
            self.created.borrow_mut().push(created.clone());
            Ok(created)
        }

        fn update(&self, id: &str, solution: &Solution) -> Result<Solution, RepositoryError> {
            self.updated
                .borrow_mut()
                .push((id.to_string(), solution.clone()));
            Ok(solution.clone())
        }

        fn delete(&self, id: &str) -> Result<(), RepositoryError> {
            self.deleted.borrow_mut().push(id.to_string());
            Ok(())
        }
    }

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    fn write_file(content: &str) -> PathBuf {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "quanttide-consult-cli-{}-{seq}.json",
            std::process::id()
        ));
        std::fs::write(&path, content).unwrap();
        path
    }

    fn solution(name: &str) -> Solution {
        Solution::new(ID, name, "标题", "摘要", "## 方案\n")
    }

    #[test]
    fn create_allows_missing_id_and_checks_domain_rules() {
        let valid = Solution::new("", "vibe-coding", "AI 编程", "摘要", "## 方案\n");
        assert!(validate_new(&valid).is_ok());

        let invalid = Solution::new("", "vibe-coding", "", "摘要", "## 方案\n");
        assert!(validate_new(&invalid).is_err());
    }

    #[test]
    fn update_requires_matching_ids_and_fills_missing_id() {
        let existing = solution("vibe-coding");

        let mut other = existing.clone();
        other.id = OTHER_ID.to_string();
        assert!(with_target_id(other, &existing).is_err());

        let mut missing = existing.clone();
        missing.id = String::new();
        let aligned = with_target_id(missing, &existing).unwrap();
        assert_eq!(aligned.id, ID);
    }

    #[test]
    fn create_validates_before_repository_write() {
        let repo = Memory::new(Vec::new());
        let file = write_file(r#"{"name":"bad","title":"","content":"正文"}"#);
        let result = run(
            &SolutionCommand::Create { file },
            &repo,
            "https://api.quanttide.com/qtcloud-consult",
        );
        assert!(matches!(
            result,
            Err(CliError::Application(ApplicationError::Validation(_)))
        ));
        assert!(repo.created.borrow().is_empty());
    }

    #[test]
    fn update_mismatch_does_not_call_repository() {
        let repo = Memory::new(vec![solution("vibe-coding")]);
        let file = write_file(&format!(
            r#"{{"id":"{OTHER_ID}","name":"vibe-coding","title":"标题","content":"正文"}}"#
        ));
        let result = run(
            &SolutionCommand::Update {
                target: "vibe-coding".to_string(),
                file,
            },
            &repo,
            "https://api.quanttide.com/qtcloud-consult",
        );
        assert!(matches!(
            result,
            Err(CliError::Application(ApplicationError::Validation(_)))
        ));
        assert!(repo.updated.borrow().is_empty());
    }

    #[test]
    fn delete_and_get_resolve_targets() {
        let repo = Memory::new(vec![solution("vibe-coding")]);

        let get = run(
            &SolutionCommand::Get {
                target: "vibe-coding".to_string(),
            },
            &repo,
            "https://api.quanttide.com/qtcloud-consult",
        );
        assert!(get.is_ok());

        let delete = run(
            &SolutionCommand::Delete {
                target: "vibe-coding".to_string(),
            },
            &repo,
            "https://api.quanttide.com/qtcloud-consult",
        );
        assert!(delete.is_ok());
        assert_eq!(repo.deleted.borrow().as_slice(), [ID.to_string()]);
    }

    #[test]
    fn get_missing_target_is_not_found() {
        let repo = Memory::new(vec![solution("vibe-coding")]);
        let result = run(
            &SolutionCommand::Get {
                target: "vibe-working".to_string(),
            },
            &repo,
            "https://api.quanttide.com/qtcloud-consult",
        );
        assert!(matches!(
            result,
            Err(CliError::Application(ApplicationError::NotFound { .. }))
        ));
    }
}
