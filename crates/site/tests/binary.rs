//! Tests of the `site` binary: arguments, root check and exit codes (AC-19, THR-02).
mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use common::TempDir;

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_site"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run site")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn fake_root(name: &str) -> TempDir {
    let t = TempDir::new(name);
    fs::create_dir_all(t.path().join(".factory9/roadmap")).unwrap();
    fs::write(t.path().join("Cargo.toml"), "").unwrap();
    t
}

#[test]
fn ac19_thr02_out_argument_is_unknown() {
    let t = fake_root("arg-out");
    let o = run(t.path(), &["--out", "x"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("site: unknown argument '--out'"));
    assert!(!t.path().join("target").exists());
}

#[test]
fn ac19_help_prints_usage_and_exits_0() {
    let t = TempDir::new("help");
    fs::create_dir_all(t.path()).unwrap();
    for flag in ["-h", "--help"] {
        let o = run(t.path(), &[flag]);
        assert_eq!(o.status.code(), Some(0));
        assert!(String::from_utf8_lossy(&o.stdout).contains("Usage: site"));
    }
}

#[test]
fn ac19_help_with_extra_argument_is_unknown() {
    let t = TempDir::new("help-extra");
    fs::create_dir_all(t.path()).unwrap();
    let o = run(t.path(), &["--help", "x"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn ac19_outside_repository_root_exits_2() {
    let crates = common::repo_root().join("crates");
    let o = run(&crates, &[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("site: run from the repository root"));
}

#[test]
fn ac19_unwritable_output_names_target_site() {
    let t = fake_root("target-file");
    fs::write(t.path().join("target"), "x").unwrap();
    let o = run(t.path(), &[]);
    assert_eq!(o.status.code(), Some(2));
    let err = stderr(&o);
    assert!(
        err.contains("target/site") && err.starts_with("site: cannot write"),
        "{err}"
    );
}
