#![cfg(feature = "rpc")]
use driftwillow_world::World;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};
struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn launch(database: &std::path::Path, token: &str) -> (Running, SocketAddr) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_driftwillow-server"))
        .arg(database)
        .arg("0")
        .env("DRIFTWILLOW_LOCAL_TOKEN", token)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
        let _ = tx.send(result);
    });
    let running = Running(child);
    let line = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("server startup deadline")
        .unwrap();
    let addr = line
        .trim()
        .strip_prefix("Driftwillow local service listening on ")
        .expect("listener receipt")
        .parse::<SocketAddr>()
        .unwrap();
    assert!(addr.ip().is_loopback());
    (running, addr)
}
fn call(addr: SocketAddr, method: &str, bearer: Option<&str>, data: Value) -> (u16, Value) {
    let mut socket = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    socket
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let body = data.to_string();
    let auth = bearer.map_or(String::new(), |t| format!("Authorization: Bearer {t}\r\n"));
    write!(socket,"POST /driftwillow.island.v1.IslandService/{method} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nConnect-Protocol-Version: 1\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
    let mut response = String::new();
    socket.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    let status = head
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u16>()
        .unwrap();
    // HTTP/1.1 may frame the unary response as chunked. Decode the actual
    // transport framing rather than assuming that a socket close delimits JSON.
    let payload = if head.lines().any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.eq_ignore_ascii_case("transfer-encoding")
                && value.trim().eq_ignore_ascii_case("chunked")
        })
    }) {
        let mut bytes = body;
        let mut decoded = String::new();
        loop {
            let (size, rest) = bytes.split_once("\r\n").unwrap();
            let count = usize::from_str_radix(size.split(';').next().unwrap(), 16).unwrap();
            if count == 0 {
                break;
            }
            let (chunk, rest) = rest.split_at(count);
            decoded.push_str(chunk);
            assert!(decoded.len() <= 32768);
            bytes = rest.strip_prefix("\r\n").unwrap();
        }
        decoded
    } else {
        body.to_owned()
    };
    (status, serde_json::from_str(&payload).unwrap())
}
#[test]
fn loopback_process_persists_and_requires_authorization_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("test.sqlite");
    let token = "01".repeat(32); // synthetic fixture, never a default
    let (first, addr) = launch(&db, &token);
    let snapshot = World::new(42).save_hex();
    let (status, _) = call(
        addr,
        "PutIsland",
        None,
        json!({"slot":"home","snapshot":snapshot}),
    );
    assert_eq!(status, 401);
    let (status, body) = call(
        addr,
        "PutIsland",
        Some(&token),
        json!({"slot":"home","snapshot":snapshot}),
    );
    assert_eq!(status, 200);
    assert_eq!(body["revision"], "1");
    drop(first);
    let (_second, addr) = launch(&db, &token);
    assert_eq!(call(addr, "GetIsland", None, json!({"slot":"home"})).0, 401);
    let (status, body) = call(addr, "GetIsland", Some(&token), json!({"slot":"home"}));
    assert_eq!(status, 200);
    assert_eq!(body["snapshot"], snapshot);
    assert_eq!(body["revision"], "1");
}
#[test]
fn fails_closed_without_valid_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("test.sqlite");
    for (args, token) in [
        (vec![], ""),
        (vec![db.to_str().unwrap(), "bad"], ""),
        (vec![db.to_str().unwrap(), "0", "extra"], ""),
        (vec![db.to_str().unwrap(), "0"], "invalid"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_driftwillow-server"))
            .args(args)
            .env("DRIFTWILLOW_LOCAL_TOKEN", token)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
    assert!(!db.exists());
}
