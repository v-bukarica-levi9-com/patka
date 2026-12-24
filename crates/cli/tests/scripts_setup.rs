//! Tests of `scripts/setup` against fake tools: AC-05, AC-06, AC-07, AC-08, THR-01, THR-02, NFR-01.

mod common;
use common::{ScriptEnv, Shell, tree_snapshot};

const SHELLS: [Shell; 2] = [Shell::Dash, Shell::BashPosix];
const ASK: &str = "Install? [y/N]";
const BUILD: &str = "cargo build --locked --workspace";
const SHOW_RUSTUP: &str = "setup: will install rustup (latest installer) from https://sh.rustup.rs";

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).to_string()
}

fn pinned() -> (String, String) {
    let root = common::workspace_root();
    let toolchain = std::fs::read_to_string(root.join("rust-toolchain.toml")).unwrap();
    let chan = toolchain
        .lines()
        .find_map(|l| l.strip_prefix("channel = \""))
        .unwrap()
        .trim_end_matches('"')
        .to_string();
    let docker = std::fs::read_to_string(root.join(".devcontainer/Dockerfile")).unwrap();
    let deny = docker
        .lines()
        .find_map(|l| l.strip_prefix("ARG CARGO_DENY_VERSION="))
        .unwrap()
        .to_string();
    (chan, deny)
}

/// What is on the fake machine at the start.
#[derive(Clone, Copy)]
struct Start {
    git: bool,
    curl: bool,
    rustup: bool,
    deny: Option<&'static str>, // None: absent; Some("") the pinned version
}

impl Start {
    fn all() -> Start {
        Start {
            git: true,
            curl: true,
            rustup: true,
            deny: Some(""),
        }
    }
    fn nothing() -> Start {
        Start {
            rustup: false,
            deny: None,
            ..Start::all()
        }
    }
}

fn rustup_answers(chan: &str) -> (String, String) {
    (
        format!("{chan}-aarch64-unknown-linux-gnu (default)\n"),
        "cargo-aarch64-unknown-linux-gnu\nrustfmt-aarch64-unknown-linux-gnu\nclippy-aarch64-unknown-linux-gnu\n"
            .to_string(),
    )
}

fn make_rustup(te: &ScriptEnv, chan: &str) {
    let (list, comps) = rustup_answers(chan);
    te.fake_tool(
        "rustup",
        &[("toolchain list", &list, 0), ("component list", &comps, 0)],
        ("", 0),
    );
}

/// Build the fake machine. When rustup is missing, the fake installer (run by `curl`'s
/// output) creates `rustup` and `cargo` fakes in `CARGO_HOME/bin`.
fn machine(te: &ScriptEnv, s: Start, installer_code: i32) {
    let (chan, deny) = pinned();
    te.link_posix_utils();
    te.fake_uname("Linux", "aarch64");
    te.fake_tool("cc", &[], ("", 0));
    if s.git {
        te.fake_tool("git", &[], ("", 0));
    }
    if let Some(v) = s.deny {
        let v = if v.is_empty() { deny.as_str() } else { v };
        te.fake_tool("cargo-deny", &[], (&format!("cargo-deny {v}\n"), 0));
    }
    if s.rustup {
        make_rustup(te, &chan);
        te.fake_tool("cargo", &[], ("", 0));
    } else {
        // the fakes the installer will put in CARGO_HOME/bin
        make_rustup(te, &chan);
        te.fake_tool("cargo", &[], ("", 0));
        let stash = te.root.join("stash");
        std::fs::create_dir_all(&stash).unwrap();
        for n in ["rustup", "cargo"] {
            std::fs::rename(te.bin().join(n), stash.join(n)).unwrap();
        }
        let log = te.log_path();
        let installer = format!(
            "#!/bin/sh\necho \"rustup-init $*\" >> '{}'\nmkdir -p \"$CARGO_HOME/bin\"\ncp '{}'/rustup '{}'/cargo \"$CARGO_HOME/bin/\"\nexit {installer_code}\n",
            log.display(),
            stash.display(),
            stash.display()
        );
        if s.curl {
            te.fake_tool("curl", &[], (&installer, 0));
        }
        return;
    }
    if s.curl {
        te.fake_tool("curl", &[], ("", 0));
    }
}

struct Row {
    name: &'static str,
    start: Start,
    args: &'static [&'static str],
    stdin: Option<&'static str>, // None: /dev/null without a terminal
    installer_code: i32,
    exit: i32,
    stderr_has: &'static [&'static str],
    calls: Option<&'static [&'static str]>, // exact install/build lines; None: not checked
}

const INSTALL_RUSTUP: [&str; 2] = [
    "curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs",
    "rustup-init -y --no-modify-path --default-toolchain none --profile minimal",
];

/// The log without the read-only checks.
fn effective(calls: &[String]) -> Vec<String> {
    let read_only = [
        "uname",
        "rustup toolchain list",
        "rustup component list",
        "cargo-deny --version",
    ];
    calls
        .iter()
        .filter(|c| !read_only.iter().any(|p| c.starts_with(p)))
        .cloned()
        .collect()
}

/// AC-05, AC-06, AC-07, THR-01, THR-02, NFR-01: setup asks, installs, refuses.
#[test]
fn ac05_ac06_ac07_setup_table() {
    let (chan, deny) = pinned();
    let toolchain_line = format!(
        "rustup toolchain install {chan} --profile minimal --component rustfmt --component clippy"
    );
    let deny_line = format!("cargo install --locked cargo-deny@{deny}");
    let all_installs: Vec<&'static str> = INSTALL_RUSTUP
        .iter()
        .map(|s| s.to_string())
        .chain([toolchain_line, deny_line, BUILD.to_string()])
        .map(|s| &*Box::leak(s.into_boxed_str()))
        .collect();
    let all_installs: &'static [&'static str] = Box::leak(all_installs.into_boxed_slice());
    let rows = [
        Row {
            name: "rustup, y y y (terminal)",
            start: Start::nothing(),
            args: &[],
            stdin: Some("y\nYES\ny\n"),
            installer_code: 0,
            exit: 0,
            stderr_has: &[SHOW_RUSTUP, ASK],
            calls: Some(all_installs),
        },
        Row {
            name: "rustup, n",
            start: Start::nothing(),
            args: &[],
            stdin: Some("n\n"),
            installer_code: 0,
            exit: 1,
            stderr_has: &["setup: rustup not installed"],
            calls: Some(&[]),
        },
        Row {
            name: "rustup, empty line",
            start: Start::nothing(),
            args: &[],
            stdin: Some("\n"),
            installer_code: 0,
            exit: 1,
            stderr_has: &["setup: rustup not installed"],
            calls: Some(&[]),
        },
        Row {
            name: "rustup, no terminal",
            start: Start::nothing(),
            args: &[],
            stdin: None,
            installer_code: 0,
            exit: 1,
            stderr_has: &["setup: nothing installed: run from a terminal or with --yes"],
            calls: Some(&[]),
        },
        Row {
            name: "rustup, --yes",
            start: Start::nothing(),
            args: &["--yes"],
            stdin: None,
            installer_code: 0,
            exit: 0,
            stderr_has: &[SHOW_RUSTUP, ASK, "Add "],
            calls: Some(all_installs),
        },
        Row {
            name: "cargo-deny 0.21.0, y",
            start: Start {
                deny: Some("0.21.0"),
                ..Start::all()
            },
            args: &[],
            stdin: Some("y\n"),
            installer_code: 0,
            exit: 0,
            stderr_has: &[
                "setup: will install cargo-deny 0.22.3 from crates.io (cargo install --locked)",
            ],
            calls: Some(&["cargo install --locked cargo-deny@0.22.3", BUILD]),
        },
        Row {
            name: "no git, --yes",
            start: Start {
                git: false,
                ..Start::nothing()
            },
            args: &["--yes"],
            stdin: None,
            installer_code: 0,
            exit: 1,
            stderr_has: &["missing: git: "],
            calls: Some(&[]),
        },
        Row {
            name: "no rustup, no curl, --yes",
            start: Start {
                curl: false,
                ..Start::nothing()
            },
            args: &["--yes"],
            stdin: None,
            installer_code: 0,
            exit: 1,
            stderr_has: &["missing: curl: ", "(needs administrator rights)"],
            calls: Some(&[]),
        },
        Row {
            name: "installer fails, --yes",
            start: Start::nothing(),
            args: &["--yes"],
            stdin: None,
            installer_code: 1,
            exit: 1,
            stderr_has: &["setup: failed: rustup installer from https://sh.rustup.rs"],
            calls: Some(&[INSTALL_RUSTUP[0], INSTALL_RUSTUP[1]]),
        },
    ];
    for shell in SHELLS {
        for r in &rows {
            let te = ScriptEnv::new();
            machine(&te, r.start, r.installer_code);
            let before = tree_snapshot(&te.repo());
            let tty = [("ALG_SCRIPTS_ASSUME_TTY", "1")];
            let env: &[(&str, &str)] = if r.stdin.is_some() { &tty } else { &[] };
            let out = te.run_script(shell, "setup", r.args, r.stdin.map(str::as_bytes), env);
            let what = format!("{shell:?} {}", r.name);
            let err = text(&out.stderr);
            assert_eq!(out.status.code(), Some(r.exit), "{what}: {err}");
            assert_eq!(
                text(&out.stdout),
                "",
                "{what}: stdout carries only tool output"
            );
            for s in r.stderr_has {
                assert!(err.contains(s), "{what}: {s:?} not in {err:?}");
            }
            if let Some(expected) = r.calls {
                assert_eq!(effective(&te.calls()), expected, "{what}");
            }
            if r.exit == 0 && r.args == ["--yes"] {
                for p in [
                    ".profile",
                    ".bashrc",
                    ".bash_profile",
                    ".zshrc",
                    ".zprofile",
                    ".config/fish/config.fish",
                ] {
                    assert!(!te.home().join(p).exists(), "{what}: {p} was written");
                }
                let after = tree_snapshot(&te.repo());
                assert_eq!(before, after, "{what}: the repo copy changed");
            }
        }
    }
}

/// AC-08: with everything present, setup asks nothing, installs nothing, builds only.
#[test]
fn ac08_second_run_table() {
    let rows: [(&str, Option<&str>); 2] =
        [("terminal, no option", Some("")), ("stdin /dev/null", None)];
    for shell in SHELLS {
        for (name, stdin) in rows {
            let te = ScriptEnv::new();
            machine(&te, Start::all(), 0);
            let lock = std::fs::read(te.repo().join("Cargo.lock")).unwrap();
            let out = te.run_script(shell, "setup", &[], stdin.map(str::as_bytes), &[]);
            let what = format!("{shell:?} {name}");
            let err = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{what}: {err}");
            assert!(!err.contains("Install?"), "{what}: {err}");
            assert_eq!(effective(&te.calls()), vec![BUILD.to_string()], "{what}");
            assert_eq!(
                std::fs::read(te.repo().join("Cargo.lock")).unwrap(),
                lock,
                "{what}"
            );
        }
    }
}
