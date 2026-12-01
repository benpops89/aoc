#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver};

/// One-shot HTTP stub: serves `response` to the first request and sends the raw
/// request text (headers and body) back on the channel.
pub fn stub(response: &'static str) -> (String, Receiver<String>) {
    serve(vec![response])
}

fn serve(responses: Vec<&'static str>) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for response in responses {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let request = read_request(&mut stream);
            let _ = tx.send(request);
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    (format!("http://{addr}"), rx)
}

fn read_request(stream: &mut TcpStream) -> String {
    let mut data = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
        let Some(head_end) = data.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let headers = String::from_utf8_lossy(&data[..head_end]).to_lowercase();
        let content_length = headers
            .lines()
            .find_map(|line| line.strip_prefix("content-length:"))
            .and_then(|value| value.trim().parse::<usize>().ok())
            .unwrap_or(0);
        if data.len() >= head_end + 4 + content_length {
            break;
        }
    }
    String::from_utf8_lossy(&data).to_string()
}

/// An HTTP response with the given raw body, so Content-Length is never wrong.
pub fn http_ok(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
}

/// An opencode-go-style chat completion response carrying `content`.
pub fn stub_llm(content: &str) -> (String, Receiver<String>) {
    let body = format!(
        r#"{{"choices":[{{"index":0,"message":{{"role":"assistant","content":{}}}}}]}}"#,
        serde_json::to_string(content).unwrap()
    );
    stub_raw(&body)
}

fn stub_raw(body: &str) -> (String, Receiver<String>) {
    let response: &'static str = Box::leak(
        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
            .into_boxed_str(),
    );
    stub(response)
}

/// A `Config` rooted in a temp dir whose repo root is a fresh tempdir with a mise.toml.
pub fn cfg_with_llm(base: &str, key: Option<String>) -> aoc::config::Config {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("mise.toml"), "").unwrap();
    let global = aoc::cli::Global { lang: None, year: Some(2026), offline: false };
    let mut cfg =
        aoc::config::Config::resolve(&global, root.path(), &|_k: &str| None).unwrap();
    cfg.llm.base_url = base.to_string();
    cfg.llm.api_key = key;
    std::mem::forget(root);
    cfg
}
