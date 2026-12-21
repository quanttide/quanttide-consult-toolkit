#![cfg(feature = "http")]

//! HTTP 仓储契约测试：本地桩服务驱动 `HttpSolutionRepository`，验证五动词的路由、
//! 鉴权头、报文解析与错误映射。

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use quanttide_consult::http::{HttpConsultationRepository, HttpSolutionRepository};
use quanttide_consult::{
    Consultation, ConsultationFilter, ConsultationRepository, ConsultationStatus, RepositoryError,
    Solution, SolutionRepository,
};

const ID: &str = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";
const TOKEN: &str = "qtpat_test";

#[derive(Clone, Debug)]
struct RecordedRequest {
    method: String,
    target: String,
    headers: BTreeMap<String, String>,
    body: String,
}

struct StubServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl StubServer {
    fn start<F>(handler: F) -> Self
    where
        F: Fn(&RecordedRequest) -> (u16, &'static str, String) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();

        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let handler = Arc::new(handler);

        let requests_for_thread = Arc::clone(&requests);
        let stop_for_thread = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            while !stop_for_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let requests = Arc::clone(&requests_for_thread);
                        let handler = Arc::clone(&handler);
                        thread::spawn(move || {
                            handle_connection(stream, &requests, handler.as_ref());
                        });
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            addr,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for StubServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn handle_connection<F>(mut stream: TcpStream, requests: &Mutex<Vec<RecordedRequest>>, handler: &F)
where
    F: Fn(&RecordedRequest) -> (u16, &'static str, String),
{
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    requests.lock().unwrap().push(request.clone());
    let (status, reason, body) = handler(&request);
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn read_request(stream: &mut TcpStream) -> Option<RecordedRequest> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    let header_end;

    loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buffer.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_subsequence(&buffer, b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
    }

    let head = String::from_utf8_lossy(&buffer[..header_end - 4]).to_string();
    let mut lines = head.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();

    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }

    let length: usize = headers
        .get("content-length")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    while buffer.len() < header_end + length {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..n]);
    }
    let end = (header_end + length).min(buffer.len());
    let body = String::from_utf8_lossy(&buffer[header_end..end]).to_string();

    Some(RecordedRequest {
        method,
        target,
        headers,
        body,
    })
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn solution(name: &str) -> Solution {
    Solution::new(ID, name, "标题", "一句话摘要", "## 方案\n")
}

fn solution_json(name: &str) -> String {
    serde_json::to_string(&solution(name)).unwrap()
}

#[test]
fn list_reads_bare_array_and_encodes_parent() {
    let server = StubServer::start(|req| {
        if req.method == "GET" && req.target == "/solutions?parent=a%20b%26c" {
            (200, "OK", format!("[{}]", solution_json("vibe-coding")))
        } else {
            (404, "Not Found", "{}".to_string())
        }
    });
    let repo = HttpSolutionRepository::new(server.url(), None);

    let list = repo.list(Some("a b&c")).unwrap();

    assert_eq!(list, vec![solution("vibe-coding")]);
}

#[test]
fn get_returns_some_and_none_for_404() {
    let server = StubServer::start(|req| {
        if req.method == "GET" && req.target == format!("/solutions/{ID}") {
            (200, "OK", solution_json("vibe-coding"))
        } else {
            (
                404,
                "Not Found",
                r#"{"error":{"code":"not_found"}}"#.to_string(),
            )
        }
    });
    let repo = HttpSolutionRepository::new(server.url(), None);

    assert_eq!(repo.get(ID).unwrap(), Some(solution("vibe-coding")));
    assert_eq!(repo.get("missing").unwrap(), None);
}

#[test]
fn writes_carry_bearer_token_and_parse_result() {
    let server = StubServer::start(|req| match (req.method.as_str(), req.target.as_str()) {
        ("POST", "/solutions") => (201, "Created", solution_json("vibe-coding")),
        ("PUT", _) => (200, "OK", solution_json("vibe-coding")),
        ("DELETE", _) => (200, "OK", r#"{"deleted":"id"}"#.to_string()),
        _ => (404, "Not Found", "{}".to_string()),
    });
    let repo = HttpSolutionRepository::new(server.url(), Some(TOKEN.to_string()));

    let created = repo.create(&solution("vibe-coding")).unwrap();
    assert_eq!(created.name, "vibe-coding");

    // update 以入参 id 为准：body 里的 id 与路径保持一致
    let mut input = solution("vibe-coding");
    input.id = "other-id".to_string();
    let updated = repo.update(ID, &input).unwrap();
    assert_eq!(updated.id, ID);

    repo.delete(ID).unwrap();

    let requests = server.requests();
    assert_eq!(requests.len(), 3);
    for req in &requests {
        assert_eq!(
            req.headers.get("authorization").map(String::as_str),
            Some("Bearer qtpat_test")
        );
    }
    assert_eq!(requests[1].target, format!("/solutions/{ID}"));
    assert!(requests[1].body.contains(ID));
    assert!(!requests[1].body.contains("other-id"));
}

#[test]
fn write_without_token_reports_login_required_without_request() {
    let server = StubServer::start(|_| (200, "OK", solution_json("vibe-coding")));
    let repo = HttpSolutionRepository::new(server.url(), None);

    let error = repo.create(&solution("vibe-coding")).unwrap_err();

    assert_eq!(
        error,
        RepositoryError::Rejected {
            status: None,
            message: "写操作要登录身份云".to_string(),
        }
    );
    assert!(server.requests().is_empty());
}

#[test]
fn error_status_maps_to_rejected_with_body() {
    let body = r#"{"error":{"code":"invalid_solution","message":"name is required"}}"#;
    let server = StubServer::start(move |_| (400, "Bad Request", body.to_string()));
    let repo = HttpSolutionRepository::new(server.url(), Some(TOKEN.to_string()));

    let error = repo.create(&solution("vibe-coding")).unwrap_err();

    assert_eq!(
        error,
        RepositoryError::Rejected {
            status: Some(400),
            message: body.to_string(),
        }
    );
}

#[test]
fn update_and_delete_map_404_to_not_found() {
    let server = StubServer::start(|_| (404, "Not Found", "{}".to_string()));
    let repo = HttpSolutionRepository::new(server.url(), Some(TOKEN.to_string()));

    let update_error = repo.update(ID, &solution("vibe-coding")).unwrap_err();
    assert_eq!(
        update_error,
        RepositoryError::NotFound { id: ID.to_string() }
    );

    let delete_error = repo.delete(ID).unwrap_err();
    assert_eq!(
        delete_error,
        RepositoryError::NotFound { id: ID.to_string() }
    );
}

#[test]
fn unreadable_body_maps_to_unavailable() {
    let server = StubServer::start(|_| (200, "OK", "not json".to_string()));
    let repo = HttpSolutionRepository::new(server.url(), None);

    let error = repo.list(None).unwrap_err();

    assert!(matches!(error, RepositoryError::Unavailable { .. }));
}

fn consultation() -> Consultation {
    Consultation::new(ID, "怎么上线？", "一条命令上线")
}

fn consultation_json() -> String {
    serde_json::to_string(&consultation()).unwrap()
}

/// 顺序应答的最小 HTTP 桩：每条原始响应配一条请求记录，用于断言 ETag 与 If-Match。
struct RawServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl RawServer {
    fn start(responses: Vec<String>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let requests_for_thread = Arc::clone(&requests);
        let stop_for_thread = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            let mut responses = responses.into_iter();
            while !stop_for_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let Some(request) = read_request(&mut stream) else {
                            continue;
                        };
                        requests_for_thread.lock().unwrap().push(request);
                        let Some(response) = responses.next() else {
                            break;
                        };
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            addr,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for RawServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn raw_response(status: u16, reason: &str, etag: &str, body: &str) -> String {
    let etag_line = if etag.is_empty() {
        String::new()
    } else {
        format!("ETag: {etag}\r\n")
    };
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\n{etag_line}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[test]
fn consultation_list_encodes_filters() {
    let server = StubServer::start(|req| {
        if req.method == "GET"
            && req.target
                == "/consultations?status=in_progress&solution=a%20b%26c&owner=wang%20li&urgent=true"
        {
            (200, "OK", format!("[{}]", consultation_json()))
        } else {
            (404, "Not Found", "{}".to_string())
        }
    });
    let repo = HttpConsultationRepository::new(server.url(), None);
    let filter = ConsultationFilter {
        status: Some(ConsultationStatus::InProgress),
        solution: Some("a b&c".to_string()),
        owner: Some("wang li".to_string()),
        urgent: Some(true),
    };

    let list = repo.list(&filter).unwrap();

    assert_eq!(list, vec![consultation()]);
}

#[test]
fn consultation_writes_carry_bearer_token() {
    let server = StubServer::start(|req| match (req.method.as_str(), req.target.as_str()) {
        ("POST", "/consultations") => (201, "Created", consultation_json()),
        ("PUT", _) => (200, "OK", consultation_json()),
        ("DELETE", _) => (200, "OK", r#"{"deleted":"id"}"#.to_string()),
        _ => (404, "Not Found", "{}".to_string()),
    });
    let repo = HttpConsultationRepository::new(server.url(), Some(TOKEN.to_string()));

    let mut input = consultation();
    input.id = "other-id".to_string();
    repo.create(&input).unwrap();
    repo.update(ID, &input).unwrap();
    repo.delete(ID).unwrap();

    for request in server.requests() {
        assert_eq!(
            request.headers.get("authorization").map(String::as_str),
            Some(format!("Bearer {TOKEN}").as_str())
        );
    }
}

#[test]
fn consultation_get_remembers_etag_and_update_sends_if_match() {
    let body = consultation_json();
    let server = RawServer::start(vec![
        raw_response(200, "OK", "\"v1\"", &body),
        raw_response(200, "OK", "\"v2\"", &body),
    ]);
    let repo = HttpConsultationRepository::new(server.url(), Some(TOKEN.to_string()));

    let fetched = repo.get(ID).unwrap().unwrap();
    assert_eq!(fetched, consultation());

    let mut input = fetched.clone();
    input.question = "换过的问题".to_string();
    repo.update(ID, &input).unwrap();

    let requests = server.requests();
    let put = requests
        .iter()
        .find(|request| request.method == "PUT")
        .expect("应当发出 PUT");
    assert_eq!(put.target, format!("/consultations/{ID}"));
    assert_eq!(
        put.headers.get("if-match").map(String::as_str),
        Some("\"v1\"")
    );
    assert_eq!(
        put.headers.get("authorization").map(String::as_str),
        Some(format!("Bearer {TOKEN}").as_str())
    );
}

#[test]
fn consultation_conflict_maps_to_rejected_with_status() {
    let server = RawServer::start(vec![raw_response(
        412,
        "Precondition Failed",
        "",
        r#"{"error":"precondition_failed"}"#,
    )]);
    let repo = HttpConsultationRepository::new(server.url(), Some(TOKEN.to_string()));

    let error = repo.update(ID, &consultation()).unwrap_err();

    match error {
        RepositoryError::Rejected { status, .. } => assert_eq!(status, Some(412)),
        other => panic!("应当映射成 Rejected，got {other:?}"),
    }
    let request = server.requests().into_iter().next().unwrap();
    assert!(!request.headers.contains_key("if-match"));
}

#[test]
fn consultation_missing_maps_to_consultation_not_found() {
    let server = StubServer::start(|_| (404, "Not Found", "{}".to_string()));
    let repo = HttpConsultationRepository::new(server.url(), Some(TOKEN.to_string()));

    assert_eq!(repo.get("missing").unwrap(), None);
    assert_eq!(
        repo.delete("missing").unwrap_err(),
        RepositoryError::ConsultationNotFound {
            id: "missing".to_string()
        }
    );
}
