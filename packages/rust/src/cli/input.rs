use std::path::Path;

use super::execute::CliError;
use crate::domain::Solution;

/// 读一份方案文件，反序列化成 [`Solution`]。
pub(crate) fn read_solution(path: &Path) -> Result<Solution, CliError> {
    let display = path.display().to_string();
    let raw = std::fs::read_to_string(path).map_err(|err| CliError::Input {
        path: display.clone(),
        reason: err.to_string(),
    })?;
    serde_json::from_str(&raw).map_err(|err| CliError::Input {
        path: display,
        reason: err.to_string(),
    })
}
