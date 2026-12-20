use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sha2::{Digest, Sha256};

const TRICKLE_PIECE_BYTES: usize = 1000;
const TRICKLE_PAUSE: Duration = Duration::from_millis(50);

#[derive(Clone, Debug)]
pub struct Request {
    pub path: String,
    pub range: Option<String>,
    pub if_range: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub declared_length: Option<usize>,
    pub cut_after: Option<usize>,
    pub stall_after: Option<(usize, Duration)>,
    pub trickle: bool,
}

impl Reply {
    pub fn status(status: u16) -> Self {
        Self {
            status,
            ..Self::default()
        }
    }

    pub fn ok(body: &[u8]) -> Self {
        Self {
            body: body.to_vec(),
            ..Self::status(200)
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn cut_after(mut self, bytes: usize) -> Self {
        self.cut_after = Some(bytes);
        self
    }

    pub fn stall_after(mut self, bytes: usize, pause: Duration) -> Self {
        self.stall_after = Some((bytes, pause));
        self
    }

    pub fn trickle(mut self) -> Self {
        self.trickle = true;
        self
    }
}

pub fn serve_file(request: &Request, content: &[u8], etag: &str) -> Reply {
    let start = request
        .range
        .as_deref()
        .and_then(|range| range.strip_prefix("bytes="))
        .and_then(|range| range.strip_suffix('-'))
        .and_then(|start| start.parse::<usize>().ok());
    let whole = Reply::ok(content).header("ETag", etag);
    let range_applies = request
        .if_range
        .as_deref()
        .is_none_or(|validator| validator == etag);
    match start {
        Some(start) if range_applies && start >= content.len() => {
            Reply::status(416).header("Content-Range", &format!("bytes */{}", content.len()))
        }
        Some(start) if range_applies => Reply {
            status: 206,
            body: content[start..].to_vec(),
            ..Reply::default()
        }
        .header("ETag", etag)
        .header(
            "Content-Range",
            &format!("bytes {start}-{}/{}", content.len() - 1, content.len()),
        ),
        _ => whole,
    }
}

pub fn sample_body(length: usize, seed: usize) -> Vec<u8> {
    (0..length)
        .map(|at| ((at * 31 + seed) % 251) as u8)
        .collect()
}

pub fn sha_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Default)]
struct OpenCount {
    now: AtomicUsize,
    peak: AtomicUsize,
}

pub struct TestServer {
    pub base_url: String,
    requests: Arc<Mutex<Vec<Request>>>,
    open: Arc<OpenCount>,
    shutting_down: Arc<AtomicBool>,
    address: std::net::SocketAddr,
}

impl TestServer {
    pub fn start(script: impl Fn(&Request, usize) -> Reply + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test server binds");
        let address = listener.local_addr().expect("test server has an address");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let shutting_down = Arc::new(AtomicBool::new(false));
        let script = Arc::new(script);
        let open = Arc::new(OpenCount::default());
        let accept_open = Arc::clone(&open);
        let accept_requests = Arc::clone(&requests);
        let accept_shutdown = Arc::clone(&shutting_down);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if accept_shutdown.load(Ordering::Relaxed) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                let requests = Arc::clone(&accept_requests);
                let script = Arc::clone(&script);
                let open = Arc::clone(&accept_open);
                std::thread::spawn(move || {
                    let Some(request) = read_request(&stream) else {
                        return;
                    };
                    let index = {
                        let mut seen = requests.lock().expect("request log locks");
                        seen.push(request.clone());
                        seen.len() - 1
                    };
                    let now = open.now.fetch_add(1, Ordering::SeqCst) + 1;
                    open.peak.fetch_max(now, Ordering::SeqCst);
                    write_reply(stream, &script(&request, index));
                    open.now.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Self {
            base_url: format!("http://{address}"),
            requests,
            open,
            shutting_down,
            address,
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.base_url)
    }

    pub fn peak_open(&self) -> usize {
        self.open.peak.load(Ordering::SeqCst)
    }

    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().expect("request log locks").clone()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.shutting_down.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(self.address);
    }
}

fn read_request(mut stream: &TcpStream) -> Option<Request> {
    let mut raw = Vec::new();
    let mut byte = [0u8; 1];
    while !raw.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).ok()?;
        raw.push(byte[0]);
    }
    let text = String::from_utf8_lossy(&raw).to_string();
    let header = |wanted: &str| {
        text.lines().skip(1).find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case(wanted)
                .then(|| value.trim().to_string())
        })
    };
    let path = text
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .trim_start_matches('/')
        .to_string();
    Some(Request {
        path,
        range: header("range"),
        if_range: header("if-range"),
    })
}

fn write_reply(mut stream: TcpStream, reply: &Reply) {
    let length = reply.declared_length.unwrap_or(reply.body.len());
    let mut head = format!(
        "HTTP/1.1 {} Scripted\r\nContent-Length: {length}\r\nConnection: close\r\n",
        reply.status
    );
    for (name, value) in &reply.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    if stream.write_all(head.as_bytes()).is_err() {
        return;
    }
    let mut body = reply.body.as_slice();
    if let Some(cut) = reply.cut_after {
        body = &body[..cut.min(body.len())];
    }
    if let Some((bytes, pause)) = reply.stall_after {
        let (first, _) = body.split_at(bytes.min(body.len()));
        let _ = stream.write_all(first);
        let _ = stream.flush();
        std::thread::sleep(pause);
        let _ = stream.shutdown(Shutdown::Both);
        return;
    }
    if reply.trickle {
        let mut pieces = body.chunks(TRICKLE_PIECE_BYTES).peekable();
        while let Some(piece) = pieces.next() {
            if stream.write_all(piece).is_err() {
                return;
            }
            // No pause after the last piece, or the connection would count as open after the client finished.
            if pieces.peek().is_some() {
                std::thread::sleep(TRICKLE_PAUSE);
            }
        }
    } else {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Both);
}
