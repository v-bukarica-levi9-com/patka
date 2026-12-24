//! AC-08, AC-11, AC-14: `alg --version`.

mod common;

use common::{assert_one_object, run_alg, version_result_schema};
use model::versions::{ABI_VERSION, CLI_VERSION, GRAPH_SCHEMA_VERSION, SEMANTICS_VERSION};
use serde_json::json;
use std::process::{Command, Stdio};

fn expected() -> serde_json::Value {
    json!({
        "schemaVersion": "0.1",
        "command": "version",
        "status": "PASS",
        "diagnostics": [],
        "artifacts": [],
        "result": {
            "cliVersion": CLI_VERSION,
            "graphSchemaVersion": GRAPH_SCHEMA_VERSION,
            "semanticsVersion": SEMANTICS_VERSION,
            "abiVersion": ABI_VERSION,
        }
    })
}

fn check_version(flag: &str) {
    let out = run_alg(&[flag]);
    assert_eq!(out.status.code(), Some(0));
    let v = assert_one_object(&out.stdout);
    assert_eq!(v, expected());
    assert!(version_result_schema().is_valid(&v["result"]));
}

#[test]
fn ac11_long_flag() {
    check_version("--version");
}

#[test]
fn ac11_short_flag() {
    check_version("-V");
}

#[test]
fn ac11_constants_are_the_spec_values() {
    let r = &expected()["result"];
    assert_eq!(r["cliVersion"], "0.1.0");
    assert_eq!(r["graphSchemaVersion"], "0.1");
}

#[test]
fn ac11_bogus_flag_is_a_usage_error() {
    let out = run_alg(&["--version", "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    let v = assert_one_object(&out.stdout);
    assert_eq!(v["status"], "ERROR");
    assert!(v["command"].is_null() && v["result"].is_null());
    assert_eq!(v["diagnostics"][0]["code"], "USAGE_ERROR");
}

#[test]
fn ac08_version_row_is_one_object() {
    let out = run_alg(&["--version"]);
    assert_one_object(&out.stdout);
}

#[test]
fn ac14_closed_pipe_exits_4_without_panic() {
    let (reader, writer) = std::io::pipe().expect("pipe");
    drop(reader);
    let out = Command::new(env!("CARGO_BIN_EXE_alg"))
        .arg("--version")
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .expect("run alg");
    assert_eq!(out.status.code(), Some(4));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked at"));
}

#[test]
fn ac14_file_stdout_exits_0_with_one_object() {
    let dir = std::env::temp_dir().join(format!("alg-t10-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("out.json");
    let file = std::fs::File::create(&path).expect("file");
    let status = Command::new(env!("CARGO_BIN_EXE_alg"))
        .arg("--version")
        .stdout(Stdio::from(file))
        .status()
        .expect("run alg");
    assert_eq!(status.code(), Some(0));
    let bytes = std::fs::read(&path).expect("read");
    assert_one_object(&bytes);
    std::fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn ac11_repeated_version_flags_count_once() {
    for args in [&["-V", "--version"][..], &["--version", "--version"]] {
        let out = run_alg(args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert_eq!(assert_one_object(&out.stdout), expected(), "{args:?}");
    }
}

#[test]
fn ac14_closed_stdout_has_no_panic() {
    let out = Command::new("sh")
        .args(["-c", "exec \"$0\" --version >&-"])
        .arg(env!("CARGO_BIN_EXE_alg"))
        .stderr(Stdio::piped())
        .output()
        .expect("run sh");
    assert_eq!(out.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked at"));
}
