use serde_json::Value;
use std::{
    net::{TcpListener, TcpStream, UdpSocket},
    process::{self, Command, Output},
};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_portwho"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn pid_filter_selects_only_the_owner() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = server.local_addr().unwrap().port().to_string();
    let result = invoke(&[
        &port,
        "-p",
        "tcp",
        "--pid",
        &process::id().to_string(),
        "-j",
    ]);
    assert!(result.status.success());
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(!rows.is_empty() && rows.iter().all(|r| r["pid"] == process::id()));
    let other = invoke(&[&port, "-p", "tcp", "--pid", "4294967295", "-j"]);
    assert_eq!(other.status.code(), Some(1));
    assert_eq!(String::from_utf8(other.stdout).unwrap().trim(), "[]");
    assert_eq!(invoke(&["--pid", "abc"]).status.code(), Some(2));
}

fn verify(port: u16, proto: &str) {
    let output = invoke(&[&port.to_string(), "--protocol", proto, "--json"]);
    assert!(output.status.success(), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        rows.iter()
            .all(|r| r["port"] == port && r["protocol"] == proto)
    );
    assert!(
        rows.iter()
            .any(|r| r["pid"] == process::id() && r["address"] == "127.0.0.1"),
        "{rows:?}"
    );
}
#[test]
fn identifies_tcp_listener() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    verify(server.local_addr().unwrap().port(), "tcp");
}
#[test]
fn identifies_udp_owner() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    verify(socket.local_addr().unwrap().port(), "udp");
}
#[test]
fn excludes_tcp_clients() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(server.local_addr().unwrap()).unwrap();
    let port = client.local_addr().unwrap().port().to_string();
    let result = invoke(&[&port, "-p", "tcp", "-j"]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), "[]");
}
#[test]
fn rejects_invalid_arguments() {
    for args in [&["0"][..], &["65536"], &["80", "--all"], &["-p", "http"]] {
        assert_eq!(invoke(args).status.code(), Some(2));
    }
}

#[test]
fn color_is_opt_in_for_pipes_and_never_changes_json() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    for mode in ["auto", "never", "always"] {
        let result = invoke(&[&port, "--color", mode]);
        assert!(result.status.success());
        assert_eq!(result.stdout.contains(&27), mode == "always");
    }
    let json = invoke(&[&port, "--color", "always", "--json"]);
    serde_json::from_slice::<Vec<Value>>(&json.stdout).unwrap();
}
