//! Exercises Cargo dispatch and process lifetime through the installed CLI interface.
use std::{fs, net::TcpListener, path::Path, process::Command};
use tempfile::TempDir;

fn fixture() -> TempDir {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    fs::create_dir_all(dir.path().join("src/bin")).unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[package]
name = "process-fixture"
version = "0.1.0"
edition = "2024"
[features]
default = ["server"]
server = []
client = []
testing = []
[[bin]]
name = "server"
required-features = ["server"]
[[bin]]
name = "client"
required-features = ["client"]
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("src/bin/client.rs"),
        r#"
fn main() {
    assert!(!cfg!(feature = "server"));
    println!("client started");
}
"#,
    )
    .unwrap();
    fs::write(dir.path().join("src/bin/server.rs"), r#"
use std::{env, fs, net::TcpListener, path::Path, thread, time::Duration};

fn main() {
    let command = env::args().nth(1).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let file = match command.as_str() {
        "serve" => "http.addr",
        "game:serve" => "game.addr",
        _ => panic!("unexpected server command"),
    };
    fs::write(file, listener.local_addr().unwrap().to_string()).unwrap();
    for _ in 0..1000 {
        if command == "game:serve" && env::var_os("EXIT_GAME").is_some() && Path::new("http.addr").exists() {
            std::process::exit(19);
        }
        thread::sleep(Duration::from_millis(10));
    }
    std::process::exit(20);
}

#[cfg(feature = "testing")]
#[test]
fn game_test() {}
"#).unwrap();
    dir
}

fn cli(path: &Path, task: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_realm"));
    command
        .arg(task)
        .current_dir(path)
        .env("CARGO", env!("CARGO"))
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", path.join("custom build dir"));
    command
}

#[test]
fn cargo_commands_run_the_requested_targets_and_propagate_failure() {
    let dir = fixture();
    for (task, expected) in [
        ("build", ""),
        ("test", "game_test"),
        ("play", "client started"),
        ("benchmark", ""),
    ] {
        let output = cli(dir.path(), task).output().unwrap();
        assert!(
            output.status.success(),
            "{task}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
    fs::write(dir.path().join("src/bin/client.rs"), "invalid Rust").unwrap();
    assert!(!cli(dir.path(), "build").output().unwrap().status.success());
}

fn assert_listeners_closed(dir: &Path) {
    for name in ["http.addr", "game.addr"] {
        let addr = fs::read_to_string(dir.join(name)).unwrap();
        TcpListener::bind(addr).expect("server still listening after realm serve returned");
    }
}

#[test]
fn serve_reaps_both_processes_when_one_fails() {
    let dir = fixture();
    let output = cli(dir.path(), "serve")
        .env("EXIT_GAME", "1")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains("game:serve") && message.contains("19"),
        "{message}"
    );
    assert_listeners_closed(dir.path());
}

#[cfg(unix)]
#[test]
fn interrupting_the_supervisor_releases_both_listeners() {
    use rustix::process::{Pid, Signal, kill_process};
    use std::{
        thread,
        time::{Duration, Instant},
    };

    let dir = fixture();
    let mut child = cli(dir.path(), "serve").spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !["http.addr", "game.addr"]
        .iter()
        .all(|name| dir.path().join(name).is_file())
    {
        assert!(child.try_wait().unwrap().is_none() && Instant::now() < deadline);
        thread::sleep(Duration::from_millis(20));
    }
    kill_process(Pid::from_child(&child), Signal::INT).unwrap();
    assert!(child.wait().unwrap().success());
    assert_listeners_closed(dir.path());
}
