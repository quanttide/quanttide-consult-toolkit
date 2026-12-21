//! HTTP 仓储：provider `/solutions` 五个动作的 HTTP 实现。
//!
//! feature `http` 时可用，才引入 ureq；`application` 层本身不碰 HTTP。

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::{
    Consultation, ConsultationFilter, ConsultationRepository, RepositoryError, Solution,
    SolutionRepository,
};

/// HTTP 仓储：基址 + 写操作令牌，实现 [`SolutionRepository`] Port。
///
/// 读公开、写要令牌；令牌只在写操作时带上。
#[derive(Debug, Clone)]
pub struct HttpSolutionRepository {
    base: String,
    token: Option<String>,
}

impl HttpSolutionRepository {
    /// `base` 是数据面基址，尾部斜杠会去掉；`token` 只用于写操作。
    pub fn new(base: impl Into<String>, token: Option<String>) -> Self {
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            token,
        }
    }

    /// 带令牌的请求：没令牌就说清楚，别发一个注定 401 的请求。
    fn authorized(&self, request: ureq::Request) -> Result<ureq::Request, RepositoryError> {
        match &self.token {
            Some(token) => Ok(request.set("Authorization", &format!("Bearer {token}"))),
            None => Err(RepositoryError::Rejected {
                status: None,
                message: "写操作要登录身份云".to_string(),
            }),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    fn transport(&self, err: ureq::Error) -> RepositoryError {
        match err {
            // 4xx/5xx 是数据面的回答，不是网络问题：把状态码与正文原样报出来
            ureq::Error::Status(status, resp) => RepositoryError::Rejected {
                status: Some(status),
                message: resp.into_string().unwrap_or_default(),
            },
            other => RepositoryError::Unavailable {
                message: other.to_string(),
            },
        }
    }

    fn decode_list(resp: ureq::Response) -> Result<Vec<Solution>, RepositoryError> {
        resp.into_json::<Vec<Solution>>()
            .map_err(|err| RepositoryError::Unavailable {
                message: format!("数据面给的清单读不出来：{err}"),
            })
    }

    fn decode_one(resp: ureq::Response) -> Result<Solution, RepositoryError> {
        resp.into_json::<Solution>()
            .map_err(|err| RepositoryError::Unavailable {
                message: format!("数据面给的方案读不出来：{err}"),
            })
    }
}

impl SolutionRepository for HttpSolutionRepository {
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> {
        let mut url = self.url("/solutions");
        if let Some(parent) = parent {
            url.push_str("?parent=");
            url.push_str(&percent_encode(parent));
        }
        let resp = ureq::get(&url).call().map_err(|err| self.transport(err))?;
        Self::decode_list(resp)
    }

    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> {
        let url = self.url(&format!("/solutions/{id}"));
        match ureq::get(&url).call() {
            Ok(resp) => Self::decode_one(resp).map(Some),
            Err(ureq::Error::Status(404, _)) => Ok(None),
            Err(err) => Err(self.transport(err)),
        }
    }

    fn create(&self, solution: &Solution) -> Result<Solution, RepositoryError> {
        let url = self.url("/solutions");
        let resp = self
            .authorized(ureq::post(&url))?
            .send_json(solution)
            .map_err(|err| self.transport(err))?;
        Self::decode_one(resp)
    }

    fn update(&self, id: &str, solution: &Solution) -> Result<Solution, RepositoryError> {
        let url = self.url(&format!("/solutions/{id}"));
        let mut payload = solution.clone();
        // id 以入参为准：路径是 id 的唯一来源，body 与路径保持一致。
        payload.id = id.to_string();
        let resp = self
            .authorized(ureq::put(&url))?
            .send_json(&payload)
            .map_err(|err| match err {
                ureq::Error::Status(404, _) => RepositoryError::NotFound { id: id.to_string() },
                other => self.transport(other),
            })?;
        Self::decode_one(resp)
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let url = self.url(&format!("/solutions/{id}"));
        match self.authorized(ureq::delete(&url))?.call() {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(404, _)) => {
                Err(RepositoryError::NotFound { id: id.to_string() })
            }
            Err(err) => Err(self.transport(err)),
        }
    }
}

/// 咨询单的 HTTP 仓储：对着 provider `/consultations` 五动词。
///
/// 读公开、写带 Bearer；ETag 按 id 记在实例里，`put` 自动带上次读到的 `If-Match`，
/// 对不上时服务端回 412，仓储照报 `Rejected`。
#[derive(Debug, Clone)]
pub struct HttpConsultationRepository {
    base: String,
    token: Option<String>,
    etags: Arc<Mutex<BTreeMap<String, String>>>,
}

impl HttpConsultationRepository {
    /// `base` 是数据面基址，尾部斜杠会去掉；`token` 只用于写操作。
    pub fn new(base: impl Into<String>, token: Option<String>) -> Self {
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            token,
            etags: Arc::new(Mutex::new(BTreeMap::new())),
        }
    }

    fn authorized(&self, request: ureq::Request) -> Result<ureq::Request, RepositoryError> {
        match &self.token {
            Some(token) => Ok(request.set("Authorization", &format!("Bearer {token}"))),
            None => Err(RepositoryError::Rejected {
                status: None,
                message: "写操作要登录身份云".to_string(),
            }),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    fn transport(&self, err: ureq::Error) -> RepositoryError {
        match err {
            ureq::Error::Status(status, resp) => RepositoryError::Rejected {
                status: Some(status),
                message: resp.into_string().unwrap_or_default(),
            },
            other => RepositoryError::Unavailable {
                message: other.to_string(),
            },
        }
    }

    fn remember_etag(&self, id: &str, etag: Option<&str>) {
        let mut etags = self.etags.lock().unwrap();
        match etag {
            Some(value) if !value.is_empty() => {
                etags.insert(id.to_string(), value.to_string());
            }
            _ => {
                etags.remove(id);
            }
        }
    }

    fn decode_list(resp: ureq::Response) -> Result<Vec<Consultation>, RepositoryError> {
        resp.into_json::<Vec<Consultation>>()
            .map_err(|err| RepositoryError::Unavailable {
                message: format!("数据面给的咨询清单读不出来：{err}"),
            })
    }

    fn decode_one(resp: ureq::Response) -> Result<Consultation, RepositoryError> {
        resp.into_json::<Consultation>()
            .map_err(|err| RepositoryError::Unavailable {
                message: format!("数据面给的咨询读不出来：{err}"),
            })
    }

    fn take_etag(resp: &ureq::Response) -> Option<String> {
        resp.header("ETag")
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }
}

impl ConsultationRepository for HttpConsultationRepository {
    fn list(&self, filter: &ConsultationFilter) -> Result<Vec<Consultation>, RepositoryError> {
        let mut params: Vec<String> = Vec::new();
        if let Some(status) = filter.status {
            params.push(format!("status={}", status.as_str()));
        }
        if let Some(solution) = &filter.solution {
            params.push(format!("solution={}", percent_encode(solution)));
        }
        if let Some(owner) = &filter.owner {
            params.push(format!("owner={}", percent_encode(owner)));
        }
        if let Some(urgent) = filter.urgent {
            params.push(format!("urgent={urgent}"));
        }
        let mut url = self.url("/consultations");
        if !params.is_empty() {
            url.push('?');
            url.push_str(&params.join("&"));
        }
        let resp = ureq::get(&url).call().map_err(|err| self.transport(err))?;
        Self::decode_list(resp)
    }

    fn get(&self, id: &str) -> Result<Option<Consultation>, RepositoryError> {
        let url = self.url(&format!("/consultations/{id}"));
        match ureq::get(&url).call() {
            Ok(resp) => {
                let etag = Self::take_etag(&resp);
                self.remember_etag(id, etag.as_deref());
                Self::decode_one(resp).map(Some)
            }
            Err(ureq::Error::Status(404, _)) => Ok(None),
            Err(err) => Err(self.transport(err)),
        }
    }

    fn create(&self, consultation: &Consultation) -> Result<Consultation, RepositoryError> {
        let url = self.url("/consultations");
        let resp = self
            .authorized(ureq::post(&url))?
            .send_json(consultation)
            .map_err(|err| self.transport(err))?;
        let etag = Self::take_etag(&resp);
        let created = Self::decode_one(resp)?;
        self.remember_etag(&created.id, etag.as_deref());
        Ok(created)
    }

    fn update(
        &self,
        id: &str,
        consultation: &Consultation,
    ) -> Result<Consultation, RepositoryError> {
        let url = self.url(&format!("/consultations/{id}"));
        let mut payload = consultation.clone();
        payload.id = id.to_string();
        let etag = self.etags.lock().unwrap().get(id).cloned();
        let mut request = self.authorized(ureq::put(&url))?;
        if let Some(etag) = etag {
            request = request.set("If-Match", &etag);
        }
        let resp = request.send_json(&payload).map_err(|err| match err {
            ureq::Error::Status(404, _) => {
                RepositoryError::ConsultationNotFound { id: id.to_string() }
            }
            other => self.transport(other),
        })?;
        let etag = Self::take_etag(&resp);
        let updated = Self::decode_one(resp)?;
        self.remember_etag(id, etag.as_deref());
        Ok(updated)
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let url = self.url(&format!("/consultations/{id}"));
        match self.authorized(ureq::delete(&url))?.call() {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(404, _)) => {
                Err(RepositoryError::ConsultationNotFound { id: id.to_string() })
            }
            Err(err) => Err(self.transport(err)),
        }
    }
}

/// 查询参数值的百分号编码：字母数字与 `-_.~` 之外一律转义。
fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_parent_filter() {
        assert_eq!(
            percent_encode("software-engineering"),
            "software-engineering"
        );
        assert_eq!(percent_encode("a b&c"), "a%20b%26c");
    }
}
