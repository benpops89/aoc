mod support;

use aoc::cli::{Day, Part};
use aoc::fetch;

#[test]
fn input_sends_session_cookie_and_user_agent() {
    let (base, rx) = support::stub("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 4\r\n\r\na1\nb");
    let client = fetch::Client::new(base, Some("s3cr3t".into()), "my-agent");
    assert_eq!(client.input(2026, Day::new(1)).unwrap(), "a1\nb");
    let request = rx.recv().unwrap();
    assert!(request.contains("GET /2026/day/1/input"));
    let lowered = request.to_lowercase();
    assert!(lowered.contains("cookie: session=s3cr3t"));
    assert!(lowered.contains("user-agent: my-agent"));
}

#[test]
fn not_unlocked_and_expired_session_are_specific() {
    let (base, _rx) = support::stub("HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
    let err = fetch::Client::new(base, Some("s".into()), "ua")
        .input(2026, Day::new(9))
        .unwrap_err();
    assert!(err.to_string().contains("not unlocked"));

    let (base, _rx) = support::stub("HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
    let err = fetch::Client::new(base, Some("s".into()), "ua")
        .input(2026, Day::new(9))
        .unwrap_err();
    assert!(err.to_string().contains("AOC_SESSION"));
    assert_eq!(err.exit_code(), 2);
}

#[test]
fn submit_posts_level_and_trimmed_answer() {
    let (base, rx) = support::stub("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 2\r\n\r\nok");
    fetch::Client::new(base, Some("s".into()), "ua")
        .submit(2026, Day::new(3), Part::One, "  42  ")
        .unwrap();
    let request = rx.recv().unwrap();
    assert!(request.contains("POST /2026/day/3/answer"));
    assert!(request.contains("level=1"));
    assert!(request.contains("answer=42") && !request.contains("answer=%2042"));
}

#[test]
fn missing_session_names_the_variable() {
    let err = fetch::Client::new("http://127.0.0.1:1", None, "ua")
        .input(2026, Day::new(1))
        .unwrap_err();
    assert!(err.to_string().contains("AOC_SESSION"));
}
