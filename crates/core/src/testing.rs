//! A small HTTP server for tests. It needs no network.
//!
//! The `testing` feature makes it available to the tests of other crates.

pub mod blossom;
pub mod fake_s3;
pub mod hub;
pub mod relay;
pub mod signer;
pub mod sshd;

pub use hub::{HubRequest, TestHub};

/// An address on 127.0.0.1 that no server answers.
///
/// The socket stays bound for the life of the test process, and it does not
/// listen. Each connection to the port is refused, and no parallel test can
/// bind the port and answer there. The socket has no `SO_REUSEADDR`, so a
/// bind of the port with `SO_REUSEADDR` also fails.
///
/// # Panics
///
/// Panics when the system gives no socket or no port.
#[must_use]
pub fn dead_address() -> std::net::SocketAddr {
    let socket =
        socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None).expect("a socket");
    socket
        .bind(&std::net::SocketAddr::from(([127, 0, 0, 1], 0)).into())
        .expect("a port");
    let address = socket
        .local_addr()
        .expect("an address")
        .as_socket()
        .expect("an IP address");
    // The port stays held until the test process ends.
    std::mem::forget(socket);
    address
}

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

/// One response of the test server: a path, a status and a body.
pub type Route = (&'static str, u16, Vec<u8>);

/// The response of one route: a status, a body, and the additional headers.
#[derive(Debug, Clone)]
struct Response {
    status: u16,
    body: Vec<u8>,
    content_type: Option<String>,
    /// When false, a `HEAD` response has no `Content-Length`, and a `GET`
    /// with a `Range` gets a 206 response with `Content-Range`.
    head_length: bool,
    delay: std::time::Duration,
}

type Routes = Arc<Mutex<HashMap<String, Response>>>;

/// An HTTP server on a loopback port. It answers each `GET` and `HEAD` with
/// the route for the path and the query, else the route for the path alone,
/// or with status 404. For a path that starts with `/v1/feed`, the body of that 404 is
/// the body of Music Index. A route with a 3xx status is a redirect, and its body is the `Location` address.
#[derive(Debug)]
pub struct TestServer {
    port: u16,
    routes: Routes,
    seen: Arc<Mutex<Vec<String>>>,
}

impl TestServer {
    /// Start a server with these routes.
    ///
    /// # Panics
    ///
    /// Panics when the server cannot listen on a loopback port.
    #[must_use]
    pub fn start(routes: Vec<Route>) -> Self {
        Self::start_with_probe_folder(routes, None)
    }

    /// Serve probe files from the SFTP test server folder.
    ///
    /// # Panics
    ///
    /// Panics when the server cannot listen on the loopback interface.
    #[must_use]
    pub fn serve_probe_folder(root: std::path::PathBuf) -> Self {
        Self::start_with_probe_folder(Vec::new(), Some(root))
    }

    fn start_with_probe_folder(routes: Vec<Route>, root: Option<std::path::PathBuf>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        let port = listener.local_addr().expect("a local address").port();
        let routes: HashMap<String, Response> = routes
            .into_iter()
            .map(|(path, status, body)| {
                let response = Response {
                    status,
                    body,
                    content_type: None,
                    head_length: true,
                    delay: std::time::Duration::ZERO,
                };
                (path.to_owned(), response)
            })
            .collect();
        let routes = Arc::new(Mutex::new(routes));
        let shared = Arc::clone(&routes);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen_paths = Arc::clone(&seen);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    continue;
                }
                // Read the headers to the empty line.
                let mut header = String::new();
                let mut range = false;
                while reader.read_line(&mut header).is_ok() && header.trim() != "" {
                    range |= header.to_ascii_lowercase().starts_with("range:");
                    header.clear();
                }
                let method = line.split_whitespace().next().unwrap_or("GET").to_owned();
                let target = line.split_whitespace().nth(1).unwrap_or("/").to_owned();
                let path = target.split('?').next().unwrap_or(&target).to_owned();
                if let Ok(mut seen) = seen_paths.lock() {
                    seen.push(path.clone());
                }
                // A route with a query in its key wins over the route for
                // the path alone.
                let route = shared
                    .lock()
                    .ok()
                    .and_then(|r| r.get(&target).or_else(|| r.get(&path)).cloned())
                    .or_else(|| {
                        let file = path.strip_prefix('/')?;
                        if !file.starts_with(".studio-probe-") || file.contains(['/', '\\']) {
                            return None;
                        }
                        let body = std::fs::read(root.as_ref()?.join(file)).ok()?;
                        Some(Response {
                            status: 200,
                            body,
                            content_type: None,
                            head_length: true,
                            delay: std::time::Duration::ZERO,
                        })
                    })
                    .unwrap_or(Response {
                        status: 404,
                        body: if path.contains("/v1/feed") {
                            br#"{"error":"feed not found"}"#.to_vec()
                        } else {
                            b"not found".to_vec()
                        },
                        content_type: None,
                        head_length: true,
                        delay: std::time::Duration::ZERO,
                    });
                let _ = stream.write_all(&route.answer(&method, range));
            }
        });
        Self { port, routes, seen }
    }

    /// The number of requests that this server got for a path.
    ///
    /// # Panics
    ///
    /// Panics when the lock of the request list is poisoned.
    #[must_use]
    pub fn requests(&self, path: &str) -> usize {
        let seen = self.seen.lock().expect("the request list lock");
        seen.iter().filter(|seen| seen.as_str() == path).count()
    }

    /// The number of requests that this server got for all paths.
    ///
    /// # Panics
    ///
    /// Panics when the lock of the request list is poisoned.
    #[must_use]
    pub fn total_requests(&self) -> usize {
        self.seen.lock().expect("the request list lock").len()
    }

    /// The full address of a path on this server.
    #[must_use]
    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    /// The loopback port of this server.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Add or replace a route while the server runs.
    ///
    /// # Panics
    ///
    /// Panics when the route table lock is poisoned.
    pub fn set(&self, path: &str, status: u16, body: Vec<u8>) {
        self.put(
            path,
            Response {
                status,
                body,
                content_type: None,
                head_length: true,
                delay: std::time::Duration::ZERO,
            },
        );
    }

    /// Add a route that waits before it answers.
    pub fn set_delayed(&self, path: &str, status: u16, body: Vec<u8>, delay: std::time::Duration) {
        self.put(
            path,
            Response {
                status,
                body,
                content_type: None,
                head_length: true,
                delay,
            },
        );
    }

    /// Add a file route with a `Content-Type`. When `head_length` is false,
    /// a `HEAD` response has no `Content-Length`, and only a range request
    /// gives the size.
    pub fn set_file(&self, path: &str, body: Vec<u8>, content_type: &str, head_length: bool) {
        self.put(
            path,
            Response {
                status: 200,
                body,
                content_type: Some(content_type.to_owned()),
                head_length,
                delay: std::time::Duration::ZERO,
            },
        );
    }

    fn put(&self, path: &str, response: Response) {
        self.routes
            .lock()
            .expect("the route table")
            .insert(path.to_owned(), response);
    }
}

impl Response {
    /// The bytes of the HTTP response to `method`.
    fn answer(&self, method: &str, range: bool) -> Vec<u8> {
        thread::sleep(self.delay);
        let mut head = String::new();
        let mut status = self.status;
        let mut body = self.body.clone();
        if (300..400).contains(&status) {
            let _ = write!(head, "Location: {}\r\n", String::from_utf8_lossy(&body));
            body.clear();
        }
        if let Some(content_type) = &self.content_type {
            let _ = write!(head, "Content-Type: {content_type}\r\n");
        }
        let total = body.len();
        if range && !self.head_length && status == 200 && total > 0 {
            status = 206;
            let _ = write!(head, "Content-Range: bytes 0-0/{total}\r\n");
            body.truncate(1);
        }
        if method == "HEAD" {
            if self.head_length {
                let _ = write!(head, "Content-Length: {total}\r\n");
            }
            body.clear();
        } else {
            let _ = write!(head, "Content-Length: {}\r\n", body.len());
        }
        let mut bytes =
            format!("HTTP/1.1 {status} X\r\n{head}Connection: close\r\n\r\n").into_bytes();
        bytes.extend_from_slice(&body);
        bytes
    }
}

/// What [`RangeServer`] records and does.
#[derive(Debug, Default)]
struct RangeState {
    /// The number of bytes after which the next answer ends, with no more
    /// bytes. The answer still states its full length.
    cut_after: Option<usize>,
    body: Arc<[u8]>,
    etag: Option<String>,
    last_modified: Option<String>,
    ignore_if_range: bool,
    /// The largest number of bytes in a 206 answer.
    range_limit: Option<usize>,
    requests: Vec<RangeRequest>,
}

/// The headers that select a range and its version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeRequest {
    /// The Range header.
    pub range: Option<String>,
    /// The If-Range header.
    pub if_range: Option<String>,
    /// The Accept-Encoding header.
    pub accept_encoding: Option<String>,
}

/// An HTTP server on a loopback port for one file. It answers a range
/// request with 206, and it can end an answer early, to test a download
/// that continues.
#[derive(Debug)]
pub struct RangeServer {
    port: u16,
    state: Arc<Mutex<RangeState>>,
}

impl RangeServer {
    /// Start a server that serves `body` at each path.
    ///
    /// # Panics
    ///
    /// Panics when the server cannot listen on a loopback port.
    #[must_use]
    pub fn start(body: Vec<u8>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        let port = listener.local_addr().expect("a local address").port();
        let state = Arc::new(Mutex::new(RangeState {
            body: body.into(),
            etag: Some(r#""first""#.to_owned()),
            ..RangeState::default()
        }));
        let shared = Arc::clone(&state);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    continue;
                }
                let mut request = RangeRequest {
                    range: None,
                    if_range: None,
                    accept_encoding: None,
                };
                let mut header = String::new();
                while reader.read_line(&mut header).is_ok() && !header.trim().is_empty() {
                    if let Some((name, value)) = header.split_once(':') {
                        if name.eq_ignore_ascii_case("range") {
                            request.range = Some(value.trim().to_owned());
                        } else if name.eq_ignore_ascii_case("if-range") {
                            request.if_range = Some(value.trim().to_owned());
                        } else if name.eq_ignore_ascii_case("accept-encoding") {
                            request.accept_encoding = Some(value.trim().to_owned());
                        }
                    }
                    header.clear();
                }
                let mut state = shared.lock().expect("the state");
                let version = state
                    .etag
                    .as_deref()
                    .filter(|etag| !etag.starts_with("W/"))
                    .or(state.last_modified.as_deref());
                let use_range = state.ignore_if_range
                    || request
                        .if_range
                        .as_deref()
                        .is_none_or(|value| version == Some(value));
                // `bytes=a-` and `bytes=a-b`.
                let (start, last) = request
                    .range
                    .as_deref()
                    .filter(|_| use_range)
                    .and_then(|r| r.strip_prefix("bytes="))
                    .and_then(|r| r.split_once('-'))
                    .map_or((None, None), |(a, b)| {
                        (a.parse::<usize>().ok(), b.parse::<usize>().ok())
                    });
                let total = state.body.len();
                if start.is_some_and(|start| start >= total) {
                    state.requests.push(request);
                    drop(state);
                    let _ = write!(
                        stream,
                        "HTTP/1.1 416 X\r\nContent-Range: bytes */{total}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                    continue;
                }
                let first = start.unwrap_or(0).min(total);
                let mut stop = last.map_or(total, |last| (last + 1).min(total)).max(first);
                if let Some(limit) = state.range_limit.filter(|_| start.is_some()) {
                    stop = stop.min(first + limit);
                }
                let mut head = if start.is_some() {
                    format!(
                        "HTTP/1.1 206 X\r\nContent-Range: bytes {first}-{}/{total}\r\n",
                        stop.saturating_sub(1)
                    )
                } else {
                    "HTTP/1.1 200 X\r\n".to_owned()
                };
                if let Some(etag) = &state.etag {
                    let _ = write!(head, "ETag: {etag}\r\n");
                }
                if let Some(last_modified) = &state.last_modified {
                    let _ = write!(head, "Last-Modified: {last_modified}\r\n");
                }
                let _ = write!(
                    head,
                    "Content-Type: audio/mpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    stop - first
                );
                let mut bytes = head.into_bytes();
                let end = state.cut_after.map_or(stop, |n| (first + n).min(stop));
                bytes.extend_from_slice(&state.body[first..end]);
                state.requests.push(request);
                drop(state);
                let _ = stream.write_all(&bytes);
            }
        });
        Self { port, state }
    }

    /// The full address of a path on this server.
    #[must_use]
    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    /// End each later answer after `bytes` bytes of the body, or serve the
    /// whole body again with `None`.
    ///
    /// # Panics
    ///
    /// Panics when the state lock is poisoned.
    pub fn cut_after(&self, bytes: Option<usize>) {
        self.state.lock().expect("the state").cut_after = bytes;
    }

    /// Set the bytes and version headers for subsequent responses.
    ///
    /// # Panics
    ///
    /// Panics when the state lock is poisoned.
    pub fn set_file(&self, body: Vec<u8>, etag: Option<&str>, last_modified: Option<&str>) {
        let mut state = self.state.lock().expect("the state");
        state.body = body.into();
        state.etag = etag.map(str::to_owned);
        state.last_modified = last_modified.map(str::to_owned);
    }

    /// Answer Range requests without checking If-Range.
    ///
    /// # Panics
    ///
    /// Panics when the state lock is poisoned.
    pub fn ignore_if_range(&self) {
        self.state.lock().expect("the state").ignore_if_range = true;
    }

    /// Give a maximum of `bytes` bytes in each 206 answer.
    ///
    /// # Panics
    ///
    /// Panics when the state lock is poisoned.
    pub fn limit_range(&self, bytes: usize) {
        self.state.lock().expect("the state").range_limit = Some(bytes);
    }

    /// The range headers from each request, in order.
    ///
    /// # Panics
    ///
    /// Panics when the state lock is poisoned.
    #[must_use]
    pub fn requests(&self) -> Vec<RangeRequest> {
        self.state.lock().expect("the state").requests.clone()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_dead_address_holds_its_port_and_refuses_each_connection() {
        let address = super::dead_address();
        // A test server binds with SO_REUSEADDR, as the std listener does.
        assert!(
            std::net::TcpListener::bind(address).is_err(),
            "a second server could bind the port of {address}"
        );
        let error = std::net::TcpStream::connect(address).expect_err("a refusal");
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::ConnectionRefused,
            "{error}"
        );
    }
}
