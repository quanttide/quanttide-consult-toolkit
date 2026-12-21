//! 咨询单存取的 Port 与查询条件。
//!
//! 与 [`SolutionRepository`](super::SolutionRepository) 同一套形状：
//! 只做存取，不掺业务规则；校验与状态流转由 Domain 完成。

use super::repository::RepositoryError;
use crate::domain::{Consultation, ConsultationStatus};

/// 咨询清单的过滤条件；字段为空表示不过滤。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsultationFilter {
    /// 只看某个状态。
    pub status: Option<ConsultationStatus>,
    /// 只看关联某个方案的咨询（方案的 `name`）。
    pub solution: Option<String>,
    /// 只看某位提问人（精确匹配 `owner`）。
    pub owner: Option<String>,
    /// 只看是否阻塞工作。
    pub urgent: Option<bool>,
}

/// 咨询单存取的 Port：五个方法只做存取，不掺业务规则。
///
/// `update` 是替换语义：不做字段合并、不做局部更新；id 以入参为准。
/// 写操作的身份归属与反馈作者由服务端按调用方身份回填，客户端留空即可。
pub trait ConsultationRepository {
    /// 列咨询单；给了过滤条件就精确过滤。
    fn list(&self, filter: &ConsultationFilter) -> Result<Vec<Consultation>, RepositoryError>;

    /// 按 id 取咨询单；不存在回 `Ok(None)`，"读不到"不伪装成"没有"。
    fn get(&self, id: &str) -> Result<Option<Consultation>, RepositoryError>;

    /// 新建咨询单；id 可空，缺省由存储端生成。
    fn create(&self, consultation: &Consultation) -> Result<Consultation, RepositoryError>;

    /// 整条替换；id 以入参为准。
    fn update(
        &self,
        id: &str,
        consultation: &Consultation,
    ) -> Result<Consultation, RepositoryError>;

    /// 删除咨询单；只删这一条。
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;
}
