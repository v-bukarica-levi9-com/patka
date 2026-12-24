//! Tests of `scripts/run` (AC-09, THR-03) with the real cargo and alg, and of `scripts/check`.

mod common;
use common::{ScriptEnv, assert_one_object, workspace_root};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Run the real workspace's `scripts/run` with the harness `bin/` (fake `uname`) first on PATH,
/// then the folder of the cargo that runs this test (rustc is beside it).
fn run_real(te: &ScriptEnv, cwd: &Path, target: &Path, args: &[&str], with_cargo: bool) -> Output {
    let mut path = vec![te.bin()];
    if with_cargo {
        // The real build needs the system linker driver and linker.
        for tool in ["cc", "ld"] {
            let link = te.bin().join(tool);
            if !link.exists() {
                let real = std::env::split_paths(&std::env::var_os("PATH").unwrap())
                    .map(|d| d.join(tool))
                    .find(|p| p.is_file())
                    .unwrap_or_else(|| panic!("`{tool}` is needed to build alg"));
                std::os::unix::fs::symlink(real, link).unwrap();
            }
        }
        path.push(PathBuf::from(env!("CARGO")).parent().unwrap().to_path_buf());
    }
    let mut cmd = Command::new(workspace_root().join("scripts/run"));
    cmd.args(args)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", std::env::join_paths(path).unwrap())
        .env("HOME", std::env::var_os("HOME").unwrap_or_default())
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_NET_OFFLINE", "true")
        .env("LC_ALL", "C");
    for key in ["CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(v) = std::env::var_os(key) {
            cmd.env(key, v);
        }
    }
    cmd.output().expect("run scripts/run")
}

fn envelope_message(out: &Output) -> (String, serde_json::Value) {
    let v = assert_one_object(&out.stdout);
    assert_eq!(v["status"], "ERROR");
    assert_eq!(v["diagnostics"][0]["code"], "USAGE_ERROR");
    (
        v["diagnostics"][0]["message"].as_str().unwrap().to_string(),
        v,
    )
}

/// AC-09, THR-03: the six rows of the table, and a failed build.
#[test]
fn ac09_run_table() {
    let te = ScriptEnv::new();
    te.fake_uname("Linux", "aarch64");
    let target = te.root.join("target");
    let cwd = te.root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();

    let out = run_real(&te, &cwd, &target, &["--version"], true);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(assert_one_object(&out.stdout)["command"], "version");

    let out = run_real(&te, &cwd, &target, &["--help"], true);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("Usage: alg"));

    for (args, expected) in [
        (vec!["--bogus"], "unknown argument or subcommand '--bogus'"),
        (vec![], "a subcommand is required"),
        (
            vec!["$(touch x)"],
            "unknown argument or subcommand '$(touch x)'",
        ),
        (vec!["a b"], "unknown argument or subcommand 'a b'"),
    ] {
        let out = run_real(&te, &cwd, &target, &args, true);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let (message, _) = envelope_message(&out);
        assert!(message.contains(expected), "{args:?}: {message}");
    }
    assert!(
        !cwd.join("x").exists(),
        "THR-03: x created in the temp folder"
    );
    assert!(
        !workspace_root().join("x").exists(),
        "THR-03: x created in the repo root"
    );

    // A failed build: cargo's own exit code, and alg is not run.
    let te = ScriptEnv::new();
    te.fake_uname("Linux", "aarch64");
    te.fake_tool("cargo", &[], ("", 101));
    let out = run_real(&te, &cwd, &target, &["--version"], false);
    assert_eq!(out.status.code(), Some(101));
    assert!(out.stdout.is_empty());
    let calls = te.calls();
    assert_eq!(
        calls.last().map(String::as_str),
        Some("cargo run --locked --quiet -p cli -- --version")
    );
    assert_eq!(calls.iter().filter(|c| c.starts_with("cargo")).count(), 1);
    assert!(calls.iter().all(|c| !c.starts_with("alg")));
}
