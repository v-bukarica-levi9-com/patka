//! Tests of the setup scripts run against fake tools. This file holds the harness smoke test.

mod common;
use common::{SHELLS, ScriptEnv, Shell, pinned_versions, text, tree_snapshot};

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
        SystemRow {
            script: "setup",
            s: "Darwin",
            m: "x86_64",
            exit: 4,
        },
        SystemRow {
            script: "run",
            s: "MINGW64_NT-10.0",
            m: "x86_64",
            exit: 4,
        },
        SystemRow {
            script: "check",
            s: "FreeBSD",
            m: "arm64",
            exit: 4,
        },
    ];
    for shell in SHELLS {
        for r in &rows {
            let te = env_with_utils();
            build(&te, &Machine::all(), (r.s, r.m)); // a supported system has every tool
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
    const US: &str = "usage: scripts/setup [--yes]";
    const UC: &str = "usage: scripts/check";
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
        UsageRow {
            script: "setup",
            args: &["--help"],
            usage: US,
            stdout: true,
            unknown: None,
            exit: 0,
        },
        UsageRow {
            script: "check",
            args: &["-x"],
            usage: UC,
            stdout: false,
            unknown: Some("-x"),
            exit: 2,
        },
        UsageRow {
            script: "setup",
            args: &["-h"],
            usage: US,
            stdout: true,
            unknown: None,
            exit: 0,
        },
        UsageRow {
            script: "check",
            args: &["-h"],
            usage: UC,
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
    /// A valid `channel` line followed by `channel = "x; rm"`.
    DuplicateChannel,
    /// A valid `ARG CARGO_DENY_VERSION=` line followed by one with `x; rm`.
    DuplicateDenyLine,
}

struct BadVersionRow {
    script: &'static str,
    args: &'static [&'static str],
    brk: Break,
    stderr: &'static str,
}

/// AC-12, THR-04: a version that cannot be read stops the script with exit 1 and no rustup or cargo call.
#[test]
fn ac12_bad_version_table() {
    let rows = [
        BadVersionRow {
            script: "doctor",
            args: &[],
            brk: Break::Channel("stable"),
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            args: &[],
            brk: Break::Channel("1.100.1; rm -rf ~"),
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            args: &[],
            brk: Break::RemoveToolchainFile,
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            args: &[],
            brk: Break::RemoveDenyLine,
            stderr: "doctor: cannot read the cargo-deny version from .devcontainer/Dockerfile\n",
        },
        BadVersionRow {
            script: "setup",
            args: &["--yes"],
            brk: Break::Channel("1.100.1; rm -rf ~"),
            stderr: "setup: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "check",
            args: &[],
            brk: Break::RemoveDenyLine,
            stderr: "check: cannot read the cargo-deny version from .devcontainer/Dockerfile\n",
        },
        BadVersionRow {
            script: "doctor",
            args: &[],
            brk: Break::DuplicateChannel,
            stderr: "doctor: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "setup",
            args: &["--yes"],
            brk: Break::DuplicateChannel,
            stderr: "setup: cannot read the toolchain version from rust-toolchain.toml\n",
        },
        BadVersionRow {
            script: "doctor",
            args: &[],
            brk: Break::DuplicateDenyLine,
            stderr: "doctor: cannot read the cargo-deny version from .devcontainer/Dockerfile\n",
        },
        BadVersionRow {
            script: "check",
            args: &[],
            brk: Break::DuplicateDenyLine,
            stderr: "check: cannot read the cargo-deny version from .devcontainer/Dockerfile\n",
        },
    ];
    for shell in SHELLS {
        for r in &rows {
            let te = env_with_utils();
            te.fake_uname("Linux", "aarch64");
            te.fake_tool("rustup", &[], ("", 0));
            te.fake_tool("cargo", &[], ("", 0));
            te.fake_tool("curl", &[], ("", 0));
            match &r.brk {
                Break::Channel(c) => te.write_repo_file(
                    "rust-toolchain.toml",
                    &format!("[toolchain]\nchannel = \"{c}\"\ncomponents = [\"rustfmt\"]\n"),
                ),
                Break::RemoveToolchainFile => te.remove_repo_file("rust-toolchain.toml"),
                Break::RemoveDenyLine => {
                    te.write_repo_file(".devcontainer/Dockerfile", "FROM scratch\n")
                }
                Break::DuplicateChannel => {
                    let (chan, _) = pinned_versions();
                    te.write_repo_file(
                        "rust-toolchain.toml",
                        &format!("[toolchain]\nchannel = \"{chan}\"\nchannel = \"x; rm\"\ncomponents = [\"rustfmt\"]\n"),
                    )
                }
                Break::DuplicateDenyLine => {
                    let (_, deny) = pinned_versions();
                    te.write_repo_file(
                        ".devcontainer/Dockerfile",
                        &format!("FROM scratch\nARG CARGO_DENY_VERSION={deny}\nARG CARGO_DENY_VERSION=x; rm\n"),
                    )
                }
            }
            let out = te.run_script(shell, r.script, r.args, None, &[]);
            let what = format!("{shell:?} {}", r.script);
            assert_eq!(out.status.code(), Some(1), "{what}");
            assert_eq!(text(&out.stderr), r.stderr, "{what}");
            assert!(
                te.calls()
                    .iter()
                    .all(|c| !["rustup", "curl", "cargo"].iter().any(|t| c.starts_with(t))),
                "{what}: {:?}",
                te.calls()
            );
        }
    }
}

/// What is on the fake machine.
struct Machine {
    git: bool,
    cc: bool,
    rustup: bool,
    toolchain: bool,
    clippy: bool,
    deny: Option<&'static str>,
    engine: Option<&'static str>,
}

impl Machine {
    fn all() -> Machine {
        Machine {
            git: true,
            cc: true,
            rustup: true,
            toolchain: true,
            clippy: true,
            deny: Some(""),
            engine: None,
        }
    }
}

fn build(te: &ScriptEnv, m: &Machine, os: (&str, &str)) {
    let (chan, deny) = pinned_versions();
    te.fake_uname(os.0, os.1);
    if m.git {
        te.fake_tool("git", &[], ("", 0));
    }
    if m.cc {
        te.fake_tool("cc", &[], ("", 0));
    }
    if m.rustup {
        let list = if m.toolchain {
            format!("{chan}-aarch64-unknown-linux-gnu (default)\n")
        } else {
            "stable-aarch64-unknown-linux-gnu\n".to_string()
        };
        let mut comps = vec![
            "cargo-aarch64-unknown-linux-gnu",
            "rustfmt-aarch64-unknown-linux-gnu",
        ];
        if m.clippy {
            comps.push("clippy-aarch64-unknown-linux-gnu");
        }
        te.fake_rustup(&list, &comps);
    }
    if let Some(v) = m.deny {
        let v = if v.is_empty() { deny.as_str() } else { v };
        te.fake_tool("cargo-deny", &[], (&format!("cargo-deny {v}\n"), 0));
    }
    if let Some(e) = m.engine {
        te.fake_tool(e, &[], ("", 0));
    }
}

fn doctor(shell: Shell, m: &Machine, os: (&str, &str), args: &[&str]) -> (Vec<String>, i32) {
    let te = env_with_utils();
    build(&te, m, os);
    let out = te.run_script(shell, "doctor", args, None, &[]);
    assert_eq!(text(&out.stderr), "", "{shell:?}");
    let lines = text(&out.stdout).lines().map(str::to_string).collect();
    (lines, out.status.code().unwrap())
}

const LINUX: (&str, &str) = ("Linux", "aarch64");
const MAC: (&str, &str) = ("Darwin", "arm64");
const SKIPPED: &str = "skipped: container engine: only needed for the Dev Container (run scripts/doctor --devcontainer)";

/// A row of the doctor table: machine, system, expected lines, exit code.
struct DoctorRow(Machine, (&'static str, &'static str), Vec<String>, i32);

/// AC-02, AC-03: the doctor table, 9 rows, under both shells.
#[test]
fn ac02_ac03_doctor_table() {
    let (v, d) = pinned_versions();
    let git_linux = "missing: git: install the package git with your system's package manager (needs administrator rights)";
    let cc_linux = "missing: cc: install build-essential (Debian, Ubuntu) or gcc with your system's package manager (needs administrator rights)";
    let last = |n: usize, names: &str| format!("doctor: {n} missing: {names}");
    let ok_tail = vec![
        "ok: git".to_string(),
        "ok: cc".to_string(),
        "ok: rustup".to_string(),
        format!("ok: toolchain {v} (rustfmt, clippy)"),
        format!("ok: cargo-deny {d}"),
        SKIPPED.to_string(),
    ];
    let mut rows: Vec<DoctorRow> = Vec::new();
    let mut all = ok_tail.clone();
    all.push("doctor: all prerequisites found".into());
    rows.push(DoctorRow(Machine::all(), LINUX, all, 0));
    let m = Machine {
        rustup: false,
        ..Machine::all()
    };
    rows.push(DoctorRow(
        m,
        LINUX,
        vec![
            "ok: git".into(),
            "ok: cc".into(),
            "missing: rustup: run scripts/setup, or see https://rustup.rs".into(),
            format!("missing: toolchain {v}: needs rustup"),
            format!("missing: cargo-deny {d}: needs rustup"),
            SKIPPED.into(),
            last(3, &format!("rustup, toolchain {v}, cargo-deny {d}")),
        ],
        1,
    ));
    let m = Machine {
        toolchain: false,
        ..Machine::all()
    };
    let mut l = ok_tail.clone();
    l[3] = format!("missing: toolchain {v}: run scripts/setup");
    l.push(last(1, &format!("toolchain {v}")));
    rows.push(DoctorRow(m, LINUX, l, 1));
    let m = Machine {
        clippy: false,
        ..Machine::all()
    };
    let mut l = ok_tail.clone();
    l[3] = format!("missing: toolchain {v} component clippy: run scripts/setup");
    l.push(last(1, &format!("toolchain {v} component clippy")));
    rows.push(DoctorRow(m, LINUX, l, 1));
    let m = Machine {
        deny: Some("0.21.0"),
        ..Machine::all()
    };
    let mut l = ok_tail.clone();
    l[4] = format!("wrong version: cargo-deny 0.21.0, needs {d}: run scripts/setup");
    l.push(last(1, &format!("cargo-deny {d}")));
    rows.push(DoctorRow(m, LINUX, l, 1));
    let m = Machine {
        git: false,
        ..Machine::all()
    };
    let mut l = ok_tail.clone();
    l[0] = git_linux.into();
    l.push(last(1, "git"));
    rows.push(DoctorRow(m, LINUX, l, 1));
    let m = Machine {
        git: false,
        ..Machine::all()
    };
    let mut l = ok_tail.clone();
    l[0] = "missing: git: run xcode-select --install".into();
    l.push(last(1, "git"));
    rows.push(DoctorRow(m, MAC, l, 1));
    let m = Machine {
        cc: false,
        ..Machine::all()
    };
    let mut l = ok_tail.clone();
    l[1] = cc_linux.into();
    l.push(last(1, "cc"));
    rows.push(DoctorRow(m, LINUX, l, 1));
    let m = Machine {
        git: false,
        rustup: false,
        ..Machine::all()
    };
    let l = vec![
        git_linux.to_string(),
        "ok: cc".into(),
        "missing: rustup: run scripts/setup, or see https://rustup.rs".into(),
        format!("missing: toolchain {v}: needs rustup"),
        format!("missing: cargo-deny {d}: needs rustup"),
        SKIPPED.into(),
        format!("doctor: 4 missing: git, rustup, toolchain {v}, cargo-deny {d}"),
    ];
    rows.push(DoctorRow(m, LINUX, l, 1));
    for shell in SHELLS {
        for (i, DoctorRow(m, os, lines, exit)) in rows.iter().enumerate() {
            let (got, code) = doctor(shell, m, *os, &[]);
            assert_eq!(&got, lines, "{shell:?} row {i}");
            assert_eq!(code, *exit, "{shell:?} row {i}");
        }
    }
}

/// AC-04: the container engine line, 3 rows.
#[test]
fn ac04_container_engine_table() {
    let engine_missing = "missing: container engine: install Docker (https://docs.docker.com/get-docker/) or Podman (https://podman.io)";
    let rows: [(Option<&'static str>, &[&str], &str, i32); 3] = [
        (None, &[], SKIPPED, 0),
        (None, &["--devcontainer"], engine_missing, 1),
        (
            Some("podman"),
            &["--devcontainer"],
            "ok: container engine podman",
            0,
        ),
    ];
    for shell in SHELLS {
        for (engine, args, line, exit) in rows {
            let m = Machine {
                engine,
                ..Machine::all()
            };
            let (got, code) = doctor(shell, &m, LINUX, args);
            assert_eq!(got[5], line, "{shell:?} {args:?}");
            assert_eq!(code, exit, "{shell:?} {args:?}");
        }
    }
}

/// AC-11: the versions doctor wants come from the repository files.
#[test]
fn ac11_versions_from_repo_table() {
    let (v, d) = pinned_versions();
    for shell in SHELLS {
        // Row 1: the repository files.
        let (got, code) = doctor(shell, &Machine::all(), LINUX, &[]);
        assert_eq!(code, 0, "{shell:?}");
        assert!(got.contains(&format!("ok: toolchain {v} (rustfmt, clippy)")));
        assert!(got.contains(&format!("ok: cargo-deny {d}")));
        // Row 2: a test copy with another channel.
        let te = env_with_utils();
        build(&te, &Machine::all(), LINUX);
        te.write_repo_file(
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"1.99.0\"\ncomponents = [\"rustfmt\", \"clippy\"]\n",
        );
        let out = te.run_script(shell, "doctor", &[], None, &[]);
        let lines: Vec<String> = text(&out.stdout).lines().map(str::to_string).collect();
        assert!(
            lines.contains(&"missing: toolchain 1.99.0: run scripts/setup".to_string()),
            "{shell:?}: {lines:?}"
        );
        assert_eq!(out.status.code(), Some(1), "{shell:?}");
    }
}

/// NFR-02: with everything present, doctor installs, downloads and builds nothing, and writes no file.
#[test]
fn nfr02_doctor_writes_nothing() {
    for shell in SHELLS {
        let te = env_with_utils();
        build(&te, &Machine::all(), LINUX);
        te.fake_tool("curl", &[], ("", 0));
        te.fake_tool("cargo", &[], ("", 0));
        let repo_before = tree_snapshot(&te.repo());
        let home_before = tree_snapshot(&te.home());
        let out = te.run_script(shell, "doctor", &[], None, &[]);
        assert_eq!(out.status.code(), Some(0), "{shell:?}");
        for c in te.calls() {
            for bad in [
                "curl",
                "rustup toolchain install",
                "rustup-init",
                "cargo install",
                "cargo build",
            ] {
                assert!(!c.starts_with(bad), "{shell:?}: {c}");
            }
        }
        assert_eq!(tree_snapshot(&te.repo()), repo_before, "{shell:?}");
        assert_eq!(tree_snapshot(&te.home()), home_before, "{shell:?}");
    }
}

// ---- Source scans of scripts/ (T7) ----

/// Every file under scripts/ as (name, lines).
fn script_files() -> Vec<(String, Vec<String>)> {
    let dir = common::workspace_root().join("scripts");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            let body = std::fs::read_to_string(&p).unwrap();
            (name, body.lines().map(str::to_string).collect())
        })
        .collect();
    files.sort();
    assert!(files.len() >= 5, "scripts/ has too few files");
    files
}

/// The lines that are not comments, with their file name and number.
fn code_lines(files: &[(String, Vec<String>)]) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    for (name, lines) in files {
        for (i, l) in lines.iter().enumerate() {
            if !l.trim_start().starts_with('#') {
                out.push((name.clone(), i + 1, l.clone()));
            }
        }
    }
    out
}

/// The words of a line, split on anything that is not a letter, digit, `_`, `-` or `.`.
fn words(line: &str) -> Vec<&str> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || "_-.".contains(c)))
        .filter(|w| !w.is_empty())
        .collect()
}

/// True when the line has digits.digits.digits.
fn has_dotted_number(line: &str) -> bool {
    let b = line.as_bytes();
    (0..b.len()).any(|i| {
        let mut j = i;
        for part in 0..3 {
            let start = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j == start {
                return false;
            }
            if part < 2 {
                if j < b.len() && b[j] == b'.' {
                    j += 1;
                } else {
                    return false;
                }
            }
        }
        true
    })
}

/// AC-11: no version number is written in a script.
#[test]
fn ac11_no_version_number_in_scripts() {
    assert!(has_dotted_number("x 1.22.3 y") && !has_dotted_number("1.2 and 3"));
    for (name, lines) in script_files() {
        for (i, l) in lines.iter().enumerate() {
            assert!(!has_dotted_number(l), "scripts/{name}:{}: {l}", i + 1);
        }
    }
}

/// The command words of a line: the first word, and each word after `;`, `&&`, `||`, `then`, `do`, `else`.
fn command_words(line: &str) -> Vec<String> {
    let spaced = line
        .replace(';', " ; ")
        .replace("&&", " && ")
        .replace("||", " || ");
    let mut out = Vec::new();
    let mut at_start = true;
    for w in spaced.split_whitespace() {
        if at_start {
            out.push(w.to_string());
        }
        at_start = matches!(w, ";" | "&&" | "||" | "then" | "do" | "else");
    }
    out
}

/// True when `$'` appears outside a single-quoted string (an ANSI-C quote).
fn has_ansi_c_quote(line: &str) -> bool {
    let mut in_single = false;
    let mut in_double = false;
    let mut prev = ' ';
    for c in line.chars() {
        if c == '\'' && !in_double {
            if !in_single && prev == '$' {
                return true;
            }
            in_single = !in_single;
        } else if c == '"' && !in_single {
            in_double = !in_double;
        }
        prev = c;
    }
    false
}

/// NFR-01: the scripts use POSIX sh only.
#[test]
fn nfr01_no_bash_only_syntax() {
    assert_eq!(
        command_words("a; local x && source y"),
        ["a", "local", "source"]
    );
    let files = script_files();
    for name in ["doctor", "setup", "run", "check"] {
        let (_, lines) = files.iter().find(|(n, _)| n == name).unwrap();
        assert_eq!(lines[0], "#!/bin/sh", "scripts/{name}");
    }
    for (name, n, l) in code_lines(&files) {
        for bad in ["[[", "=("] {
            assert!(!l.contains(bad), "scripts/{name}:{n}: `{bad}`: {l}");
        }
        assert!(!has_ansi_c_quote(&l), "scripts/{name}:{n}: `$'`: {l}");
        for w in command_words(&l) {
            assert!(
                !["local", "source", "function"].contains(&w.as_str()),
                "scripts/{name}:{n}: `{w}`: {l}"
            );
        }
    }
}

/// NFR-03: the scripts are executable in git; lib.sh is not.
#[test]
fn nfr03_git_modes() {
    use std::os::unix::fs::PermissionsExt;
    let root = common::workspace_root();
    let mut cmd = std::process::Command::new("git");
    cmd.args(["ls-files", "-s", "scripts/"]).current_dir(&root);
    let out = common::run_command(&mut cmd);
    let listing = text(&out.stdout);
    for (name, want) in [
        ("doctor", "100755"),
        ("setup", "100755"),
        ("run", "100755"),
        ("check", "100755"),
        ("lib.sh", "100644"),
    ] {
        let path = format!("scripts/{name}");
        let staged = listing.lines().find_map(|l| {
            let (meta, p) = l.split_once('\t')?;
            (p == path).then(|| meta.split(' ').next().unwrap().to_string())
        });
        let mode = staged.unwrap_or_else(|| {
            // not in the index yet: use the mode bits
            let m = std::fs::metadata(root.join(&path))
                .unwrap()
                .permissions()
                .mode();
            if m & 0o111 != 0 { "100755" } else { "100644" }.to_string()
        });
        assert_eq!(mode, want, "{path}");
    }
}

/// THR-01: the only download is the rustup installer over https.
#[test]
fn thr01_download_sources_scan() {
    let mut curls = 0;
    for (name, lines) in script_files() {
        for (i, l) in lines.iter().enumerate() {
            let at = format!("scripts/{name}:{}: {l}", i + 1);
            assert!(!l.contains("http://") && !l.contains("wget"), "{at}");
            let call = l.contains("$(curl ") || command_words(l).iter().any(|w| w == "curl");
            if call {
                curls += 1;
                assert!(l.contains("--proto '=https'"), "{at}");
                assert!(l.contains("https://sh.rustup.rs"), "{at}");
                assert_eq!(
                    l.matches("https://").count(),
                    l.matches("https://sh.rustup.rs").count(),
                    "{at}"
                );
            }
        }
    }
    assert!(curls >= 1, "no curl call found in scripts/setup");
}

/// THR-02: no privilege, no write to system folders, no shell profile; rustup does not edit PATH.
#[test]
fn thr02_no_privilege_or_profile_scan() {
    let files = script_files();
    for (name, n, l) in code_lines(&files) {
        let at = format!("scripts/{name}:{n}: {l}");
        for w in words(&l) {
            assert!(!["sudo", "su", "doas", "pkexec"].contains(&w), "{at}");
        }
        for dir in ["/etc", "/usr", "/opt"] {
            for (pos, _) in l.match_indices(dir) {
                let before = l[..pos].trim_end();
                let writes = before.ends_with('>')
                    || ["cp", "mv", "tee", "mkdir"]
                        .iter()
                        .any(|c| words(before).iter().any(|w| w == c));
                assert!(!writes, "{at}");
            }
        }
    }
    for (name, lines) in &files {
        for (i, l) in lines.iter().enumerate() {
            for p in [
                ".profile",
                ".bashrc",
                ".bash_profile",
                ".bash_login",
                ".zshrc",
                ".zprofile",
                ".zshenv",
                ".cshrc",
                "config.fish",
            ] {
                assert!(!l.contains(p), "scripts/{name}:{}: {p}", i + 1);
            }
        }
    }
    let setup = &files.iter().find(|(n, _)| n == "setup").unwrap().1;
    assert!(setup.iter().any(|l| l.contains("--no-modify-path")));
}

/// THR-03: no `eval` as a word in any script.
#[test]
fn thr03_no_eval_scan() {
    for (name, lines) in script_files() {
        for (i, l) in lines.iter().enumerate() {
            assert!(!words(l).contains(&"eval"), "scripts/{name}:{}: {l}", i + 1);
        }
    }
}

/// AC-03: a freshly written fake tool is exec'd by a script while other threads write and
/// spawn; no run fails with `Text file busy`.
#[test]
fn fake_tool_exec_under_parallel_spawns() {
    std::thread::scope(|scope| {
        for t in 0..8 {
            scope.spawn(move || {
                let te = ScriptEnv::new();
                te.write_repo_file("scripts/probe-run", "exec probe\n");
                for r in 0..50 {
                    te.fake_tool("probe", &[], (&format!("{r}\n"), 0));
                    let out = te.run_script(Shell::Dash, "probe-run", &[], None, &[]);
                    let (so, se) = (text(&out.stdout), text(&out.stderr));
                    assert!(out.status.success(), "thread {t} round {r}: {se}");
                    assert_eq!(so.trim(), r.to_string(), "thread {t} round {r}: {se}");
                    assert!(!se.contains("Text file busy"), "thread {t} round {r}: {se}");
                }
            });
        }
    });
}
