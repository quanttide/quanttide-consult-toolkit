//! 定位：依赖仓储取数，不自己访问存储。

use super::error::ApplicationError;
use super::repository::SolutionRepository;
use super::target::Target;
use crate::domain::Solution;

/// 定位一个方案：UUID 形状按 id 查；非 UUID 按 name 列清单过滤——
/// 零条 `NotFound`、一条成功、多条 `Ambiguous`。
pub fn resolve(
    repository: &dyn SolutionRepository,
    target: &Target,
) -> Result<Solution, ApplicationError> {
    match target {
        Target::Id(id) => match repository.get(id)? {
            Some(solution) => Ok(solution),
            None => Err(ApplicationError::NotFound { target: id.clone() }),
        },
        Target::Name(name) => {
            let matches: Vec<Solution> = repository
                .list(None)?
                .into_iter()
                .filter(|solution| &solution.name == name)
                .collect();
            match matches.as_slice() {
                [] => Err(ApplicationError::NotFound {
                    target: name.clone(),
                }),
                [one] => Ok(one.clone()),
                many => Err(ApplicationError::Ambiguous {
                    name: name.clone(),
                    count: many.len(),
                }),
            }
        }
    }
}
