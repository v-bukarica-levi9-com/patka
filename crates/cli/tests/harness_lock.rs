//! AC-02: the harness lock orders file writes and process spawns.
mod common;

use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use common::{ScriptEnv, lock_spawns, lock_writes, spawn_command};

/// The three tests share one process-wide lock; a waiting writer also stops new readers, so
/// they run one at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

const BLOCKED: Duration = Duration::from_millis(300);
const RELEASED: Duration = Duration::from_secs(10);

/// AC-02 (a): a spawn waits while a write guard is held, and runs after it is dropped.
#[test]
fn spawn_waits_for_write() {
    let _serial = serial();
    let guard = lock_writes();
    let (tx, rx) = mpsc::channel();
    let t = thread::spawn(move || {
        let mut child = spawn_command(Command::new("true").stdin(std::process::Stdio::null()));
        child.wait().unwrap();
        tx.send(()).unwrap();
    });
    assert!(
        rx.recv_timeout(BLOCKED).is_err(),
        "spawn ran during a write"
    );
    drop(guard);
    rx.recv_timeout(RELEASED).expect("spawn never ran");
    t.join().unwrap();
}

/// AC-02 (b): two spawn guards are held at once.
#[test]
fn spawns_share_the_lock() {
    let _serial = serial();
    let first = lock_spawns();
    let (tx, rx) = mpsc::channel();
    let t = thread::spawn(move || {
        let _second = lock_spawns();
        tx.send(()).unwrap();
    });
    rx.recv_timeout(RELEASED)
        .expect("second spawn guard blocked");
    t.join().unwrap();
    drop(first);
}

/// AC-02 (c): a write (fake_tool) waits while a spawn guard is held; the file is mode 755.
#[test]
fn write_waits_for_spawn() {
    let _serial = serial();
    let env = ScriptEnv::new();
    let guard = lock_spawns();
    let (tx, rx) = mpsc::channel();
    let t = thread::spawn(move || {
        env.fake_tool("probe", &[], ("x", 0));
        tx.send(env).unwrap();
    });
    assert!(
        rx.recv_timeout(BLOCKED).is_err(),
        "write ran during a spawn"
    );
    drop(guard);
    let env = rx.recv_timeout(RELEASED).expect("write never ran");
    t.join().unwrap();
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(env.bin().join("probe"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
}
