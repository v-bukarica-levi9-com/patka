//! AC-08, AC-12, AC-14: logs go to stderr only, at the level the flags ask for.

mod common;

use common::{assert_one_object, run_alg};
use std::process::{Command, Stdio};

fn stderr_of(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn ac12_vv_version_logs_started_and_finished() {
    let out = run_alg(&["-vv", "--version"]);
    assert_eq!(out.status.code(), Some(0));
    let v = assert_one_object(&out.stdout);
    assert_eq!(v["status"], "PASS");
    let err = stderr_of(&out);
    let started = err.lines().find(|l| l.contains("command_started"));
    assert!(
        started.is_some_and(|l| l.contains("command=\"version\"")),
        "{err}"
    );
    let finished = err.lines().find(|l| l.contains("command_finished"));
    let l = finished.unwrap_or_else(|| panic!("no command_finished: {err}"));
    assert!(l.contains("status=PASS"), "{l}");
    assert!(l.contains("exit_code=0"), "{l}");
    assert!(l.contains("duration_ms="), "{l}");
    assert!(!err.contains('\u{1b}'), "no ANSI on a pipe");
}

#[test]
fn ac12_default_level_logs_finished_only() {
    let out = run_alg(&["--version"]);
    let err = stderr_of(&out);
    assert!(err.contains("command_finished"), "{err}");
    assert!(!err.contains("command_started"), "{err}");
}

#[test]
fn ac12_quiet_logs_nothing() {
    let out = run_alg(&["-q", "--version"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty(), "{}", stderr_of(&out));
    assert_one_object(&out.stdout);
}

#[test]
fn ac12_usage_error_finished_is_error_2() {
    let out = run_alg(&["-vv", "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    let v = assert_one_object(&out.stdout);
    assert_eq!(v["status"], "ERROR");
    let err = stderr_of(&out);
    let l = err
        .lines()
        .find(|l| l.contains("command_finished"))
        .unwrap_or_else(|| panic!("no command_finished: {err}"));
    assert!(
        l.contains("status=ERROR") && l.contains("exit_code=2"),
        "{l}"
    );
    let started = err
        .lines()
        .position(|l| l.contains("command_started"))
        .unwrap_or_else(|| panic!("no command_started: {err}"));
    let finished = err.lines().position(|l| l.contains("command_finished"));
    assert!(finished.is_some_and(|f| started < f), "{err}");
}

#[test]
fn ac12_quiet_usage_error_logs_no_started() {
    let out = run_alg(&["-q", "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    assert_one_object(&out.stdout);
    assert!(!stderr_of(&out).contains("command_started"));
}

#[test]
fn ac08_logs_only_on_stderr() {
    let out = run_alg(&["-vv", "--version"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("command_started") && !stdout.contains("command_finished"));
    assert_one_object(&out.stdout);
}

#[test]
fn ac14_closed_pipe_logs_the_error_line_without_panic() {
    let (reader, writer) = std::io::pipe().expect("pipe");
    drop(reader);
    let out = Command::new(env!("CARGO_BIN_EXE_alg"))
        .arg("--version")
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .expect("run alg");
    assert_eq!(out.status.code(), Some(4));
    let err = stderr_of(&out);
    assert!(
        err.contains("ERROR") && err.contains("cannot write the output"),
        "{err}"
    );
    assert!(!err.contains("panicked at"), "{err}");
}
