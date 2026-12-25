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
    let cases: [(&[&str], &str); 3] = [
        (&["--help", "x"], "site: unknown argument 'x'"),
        (&["-h", "-h"], "site: unknown argument '-h'"),
        (&["x", "--help"], "site: unknown argument 'x'"),
    ];
    for (args, line) in cases {
        let o = run(t.path(), args);
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(stderr(&o).contains(line), "{args:?}: {}", stderr(&o));
    }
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

#[test]
fn ac01_builds_site_from_repo_root() {
    let root = common::repo_root();
    let old = root.join("target/site/docs/old.html");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(&old, "old").unwrap();
    let o = run(&root, &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert!(o.stdout.is_empty(), "stdout must be empty");
    let err = stderr(&o);
    let last = err.lines().last().unwrap();
    let pages: usize = last
        .strip_prefix("site: wrote ")
        .and_then(|r| r.strip_suffix(" pages to target/site"))
        .unwrap_or_else(|| panic!("summary line: {last}"))
        .parse()
        .unwrap();
    let out = root.join("target/site");
    for p in [
        "index",
        "architecture",
        "flows",
        "data",
        "progress",
        "documents",
    ] {
        assert!(out.join(format!("{p}.html")).is_file(), "{p}");
    }
    let docs: Vec<String> = common::files(&out)
        .into_iter()
        .filter(|f| f.starts_with("docs/") && f.ends_with(".html"))
        .collect();
    assert!(!docs.is_empty());
    assert_eq!(docs.len() + 6, pages, "one page per source document");
    assert!(!old.exists(), "docs/old.html must be gone");
}

#[test]
fn ac19_missing_model_exits_1_with_summary() {
    let t = fake_root("no-model");
    let o = run(t.path(), &[]);
    assert_eq!(o.status.code(), Some(1));
    let err = stderr(&o);
    let lines: Vec<&str> = err.lines().collect();
    assert!(
        lines.contains(&"docs/architecture-model.toml: not found"),
        "{err}"
    );
    assert_eq!(*lines.last().unwrap(), "site: 1 errors");
}
