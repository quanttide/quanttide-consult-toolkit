//! HTTP 仓储：provider `/solutions` 五个动作的 HTTP 实现。
//!
//! feature `http` 时可用，才引入 ureq；`application` 层本身不碰 HTTP。

use crate::{RepositoryError, Solution, SolutionRepository};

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
