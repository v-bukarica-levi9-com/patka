//! Tests of the setup scripts run against fake tools. This file holds the harness smoke test.

mod common;
use common::{ScriptEnv, Shell, tree_snapshot};

/// Harness: a fake tool answers and logs; both shells run a file from the temp repo.
#[test]
fn harness_fake_tool_logs_calls_and_answers() {
    for shell in [Shell::Dash, Shell::BashPosix] {
        let te = ScriptEnv::new();
        assert!(te.calls().is_empty());
        te.fake_tool("git", &[("describe", "v1\n", 0)], ("", 7));
        te.write_repo_file("scripts/probe.sh", "git describe --tags\nexit 3\n");
        let before = tree_snapshot(&te.repo());
        let out = te.run_script(shell, "probe.sh", &[], None, &[]);
        assert_eq!(String::from_utf8_lossy(&out.stdout), "v1\n", "{shell:?}");
        assert_eq!(out.status.code(), Some(3), "{shell:?}");
        assert_eq!(te.calls(), vec!["git describe --tags".to_string()]);

        te.write_repo_file("new.txt", "hello");
        let after = tree_snapshot(&te.repo());
        assert!(!before.contains_key("new.txt"));
        assert_eq!(after["new.txt"].0, 5);
    }
}

const SHELLS: [Shell; 2] = [Shell::Dash, Shell::BashPosix];

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).to_string()
}

fn env_with_utils() -> ScriptEnv {
    let te = ScriptEnv::new();
    te.link_posix_utils();
    te
}

/// A row of the AC-13 table: the script, what `uname` says, and the expected result.
struct SystemRow {
    script: &'static str,
    s: &'static str,
    m: &'static str,
    exit: i32,
}

/// AC-13: only macOS ARM64 and Linux ARM64 run; any other system stops with exit 4 before any other command.
#[test]
fn ac13_unsupported_system_table() {
    let rows = [
        SystemRow {
            script: "doctor",
            s: "Darwin",
            m: "arm64",
            exit: 0,
        },
        SystemRow {
            script: "doctor",
            s: "Linux",
            m: "aarch64",
            exit: 0,
        },
        SystemRow {
            script: "doctor",
            s: "Linux",
            m: "arm64",
            exit: 0,
        },
        SystemRow {
            script: "doctor",
            s: "Linux",
            m: "x86_64",
            exit: 4,
        },
    ];
    for shell in SHELLS {
        for r in &rows {
            let te = env_with_utils();
            te.fake_uname(r.s, r.m);
            let out = te.run_script(shell, r.script, &[], None, &[]);
            let what = format!("{shell:?} {} {} {}", r.script, r.s, r.m);
            assert_eq!(
                out.status.code(),
                Some(r.exit),
                "{what}: {}",
                text(&out.stderr)
            );
            if r.exit == 4 {
                assert_eq!(
                    text(&out.stderr),
                    format!(
                        "{}: unsupported system {} {}: supported are macOS ARM64 and Linux ARM64\n",
                        r.script, r.s, r.m
                    ),
                    "{what}"
                );
                assert!(
                    te.calls().iter().all(|c| c.starts_with("uname")),
                    "{what}: {:?}",
                    te.calls()
                );
            } else {
                assert_eq!(text(&out.stderr), "", "{what}");
            }
        }
    }
}

/// A row of the AC-14 table.
struct UsageRow {
    script: &'static str,
    args: &'static [&'static str],
    usage: &'static str,
    stdout: bool,
    unknown: Option<&'static str>,
    exit: i32,
}

/// AC-14: `-h`/`--help` print the usage to stdout (exit 0); an unknown option prints a message and the usage to stderr (exit 2).
#[test]
fn ac14_usage_table() {
    const U: &str = "usage: scripts/doctor [--devcontainer]";
    let rows = [
        UsageRow {
            script: "doctor",
            args: &["--bogus"],
            usage: U,
            stdout: false,
            unknown: Some("--bogus"),
            exit: 2,
        },
        UsageRow {
            script: "doctor",
            args: &["-h"],
            usage: U,
            stdout: true,
            unknown: None,
            exit: 0,
        },
        UsageRow {
            script: "doctor",
            args: &["--help"],
            usage: U,
            stdout: true,
            unknown: None,
            exit: 0,
        },
    ];
    for shell in SHELLS {
        for r in &rows {
            let te = env_with_utils();
            te.fake_uname("Linux", "aarch64");
            let out = te.run_script(shell, r.script, r.args, None, &[]);
            let what = format!("{shell:?} {} {:?}", r.script, r.args);
            assert_eq!(out.status.code(), Some(r.exit), "{what}");
            if r.stdout {
                assert_eq!(text(&out.stdout), format!("{}\n", r.usage), "{what}");
                assert_eq!(text(&out.stderr), "", "{what}");
            } else {
                let opt = r.unknown.unwrap();
                assert_eq!(
                    text(&out.stderr),
                    format!("{}: unknown option {opt}\n{}\n", r.script, r.usage),
                    "{what}"
                );
                assert_eq!(text(&out.stdout), "", "{what}");
            }
        }
    }
}

/// How a row of the AC-12 table breaks the repository.
enum Break {
    Channel(&'static str),
    RemoveToolchainFile,
    RemoveDenyLine,
}

struct BadVersionRow {
    script: &'static str,
    brk: Break,
    stderr: &'static str,
}

/// AC-12, THR-04: a version that cannot be read stops the script with exit 1 and no rustup or cargo call.
#[test]
fn ac12_bad_version_table() {
    let rows = [
        BadVersionRow {
            script: "doctor",
            brk: Break::Channel("stable"),
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            brk: Break::Channel("1.100.1; rm -rf ~"),
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            brk: Break::RemoveToolchainFile,
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            brk: Break::RemoveDenyLine,
            stderr: "doctor: cannot read the cargo-deny version from .devcontainer/Dockerfile\n",
        },
    ];
    for shell in SHELLS {
        for r in &rows {
            let te = env_with_utils();
            te.fake_uname("Linux", "aarch64");
            te.fake_tool("rustup", &[], ("", 0));
            te.fake_tool("cargo", &[], ("", 0));
            match &r.brk {
                Break::Channel(c) => te.write_repo_file(
                    "rust-toolchain.toml",
                    &format!("[toolchain]\nchannel = \"{c}\"\ncomponents = [\"rustfmt\"]\n"),
                ),
                Break::RemoveToolchainFile => te.remove_repo_file("rust-toolchain.toml"),
                Break::RemoveDenyLine => {
                    te.write_repo_file(".devcontainer/Dockerfile", "FROM scratch\n")
                }
            }
            let out = te.run_script(shell, r.script, &[], None, &[]);
            let what = format!("{shell:?} {}", r.script);
            assert_eq!(out.status.code(), Some(1), "{what}");
            assert_eq!(text(&out.stderr), r.stderr, "{what}");
            assert!(
                te.calls()
                    .iter()
                    .all(|c| !c.starts_with("rustup") && !c.starts_with("cargo")),
                "{what}: {:?}",
                te.calls()
            );
        }
    }
}
