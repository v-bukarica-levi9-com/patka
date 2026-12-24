//! AC-02: the harness lock orders file writes and process spawns.
mod common;

use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use common::{ScriptEnv, lock_spawns, lock_writes};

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
        let out = common::run_command(&mut Command::new("true"));
        tx.send(out.status).unwrap();
    });
    assert!(
        rx.recv_timeout(BLOCKED).is_err(),
        "spawn ran during a write"
    );
    drop(guard);
    let status = rx.recv_timeout(RELEASED).expect("spawn never ran");
    assert!(status.success(), "run_command true did not exit 0");
    t.join().unwrap();
}

/// AC-02 (b): a child start runs while another spawn guard is held.
#[test]
fn spawns_share_the_lock() {
    let _serial = serial();
    let first = lock_spawns();
    let (tx, rx) = mpsc::channel();
    let t = thread::spawn(move || {
        let out = common::run_command(&mut Command::new("true"));
        tx.send(out.status).unwrap();
    });
    let status = rx
        .recv_timeout(RELEASED)
        .expect("children must not block each other: run_command blocked");
    assert!(status.success(), "run_command true did not exit 0");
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

/// Hits of `pattern` in `text`, as `file:line: pattern`. A thread-scope spawn is no child start.
fn hits(file: &str, text: &str, pattern: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| l.contains(pattern) && !l.contains(&["scope", pattern].concat()))
        .map(|(i, _)| format!("{file}:{}: {pattern}", i + 1))
        .collect()
}

/// AC-04: a test file that uses the harness starts no child and writes no file except through
/// `common`; `common/mod.rs` has one spawn and no direct output or status call.
#[test]
fn child_starts_go_through_common() {
    let patterns = [
        [".", "spawn("].concat(),
        [".", "output("].concat(),
        [".", "status("].concat(),
        ["fs::", "write("].concat(),
        ["fs::", "copy("].concat(),
        ["File::", "create("].concat(),
        ["Open", "Options"].concat(),
    ];
    let dir = common::workspace_root().join("crates/cli/tests");
    let mut found = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        if !text.contains("ScriptEnv") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        for p in &patterns {
            found.extend(hits(&name, &text, p));
        }
    }
    let shared = std::fs::read_to_string(dir.join("common/mod.rs")).unwrap();
    let spawns = hits("common/mod.rs", &shared, &patterns[0]);
    if spawns.len() != 1 {
        found.push(format!(
            "common/mod.rs: {} spawn calls, want 1",
            spawns.len()
        ));
        found.extend(spawns);
    }
    for p in &patterns[1..3] {
        found.extend(hits("common/mod.rs", &shared, p));
    }
    assert!(
        found.is_empty(),
        "child starts outside common:\n{}",
        found.join("\n")
    );
}
