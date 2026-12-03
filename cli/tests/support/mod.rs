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
    format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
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
        format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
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

/// A response whose Content-Length is derived from the body.
pub fn body_response(body: &str) -> &'static str {
    Box::leak(
        format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}", body.len(), body)
            .into_boxed_str(),
    )
}

/// Serves `responses` in order, one per request, recording each request.
pub fn stub_sequence(responses: &[&'static str]) -> (String, Receiver<String>) {
    serve(responses.to_vec())
}

pub fn input_body() -> &'static str {
    body_response("1\n2\n")
}

pub fn page_two_parts_body() -> &'static str {
    body_response(include_str!("../fixtures/two_parts.html"))
}

pub fn page_answer_body() -> &'static str {
    body_response(include_str!("../fixtures/day07_answer.html"))
}

pub fn page_body() -> &'static str {
    body_response(include_str!("../fixtures/day01.html"))
}

pub fn llm_body() -> &'static str {
    body_response(
        r##"{"choices":[{"index":0,"message":{"role":"assistant","content":"# Objective\nCount things.\n"}}]}"##,
    )
}

/// A temp repo: a dir with an empty mise.toml and a .git marker, like a real checkout.
pub fn repo_with_mise() -> tempfile::TempDir {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("mise.toml"), "").unwrap();
    std::fs::create_dir_all(repo.path().join(".git")).unwrap();
    repo
}

pub fn aoc_cmd(root: &std::path::Path) -> assert_cmd::Command {
    let mut cmd = assert_cmd::Command::cargo_bin("aoc").unwrap();
    cmd.current_dir(root);
    cmd
}

pub fn read(root: &std::path::Path, relative: &str) -> String {
    std::fs::read_to_string(root.join(relative)).unwrap()
}

/// The next recorded request, or a failure after 5s instead of a hung test binary.
pub fn next_request(rx: &Receiver<String>) -> String {
    rx.recv_timeout(std::time::Duration::from_secs(5))
        .expect("no request reached the stub within 5s")
}

/// A fake `cabal`/`python` on PATH that records its argv and working directory.
pub fn fake_program(root: &std::path::Path, name: &str, log: &std::path::Path) -> std::path::PathBuf {
    fake_script(root, name, log, 0)
}

/// The same fake, exiting with `code`.
pub fn fake_program_exiting(root: &std::path::Path, name: &str, code: i32) -> std::path::PathBuf {
    fake_script(root, name, &root.join("calls.log"), code)
}

fn fake_script(
    root: &std::path::Path,
    name: &str,
    log: &std::path::Path,
    code: i32,
) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = root.join(".fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let path = bin.join(name);
    let script = format!(
        "#!/bin/sh\nprintf '%s %s\\n' \"$(basename \"$0\")\" \"$*\" >> '{}'\nprintf '%s\\n' \"$(basename \"$(pwd)\")\" >> '{}'\nexit {}\n",
        log.display(),
        log.display(),
        code
    );
    std::fs::write(&path, script).unwrap();
    let mut perms = std::fs::metadata(&path).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&path, perms).unwrap();
    path
}

/// An `aoc` command run in `root`, with the repo's `.fakebin` first on PATH.
pub fn aoc_with_fake_path(root: &std::path::Path, repo_root: &std::path::Path) -> assert_cmd::Command {
    let mut cmd = aoc_cmd(root);
    let path = std::env::var("PATH").unwrap_or_default();
    cmd.env(
        "PATH",
        format!("{}:{}", repo_root.join(".fakebin").display(), path),
    );
    cmd
}
