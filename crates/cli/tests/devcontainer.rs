//! Dev Container definition checks (AC-07, THR-03). Reads files only.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Lines of a Dockerfile with `\` continuations joined, comments dropped.
fn logical_lines(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for raw in text.lines() {
        let t = raw.trim();
        if cur.is_empty() && t.starts_with('#') {
            continue;
        }
        if let Some(head) = t.strip_suffix('\\') {
            cur.push_str(head);
            cur.push(' ');
        } else {
            cur.push_str(t);
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.into_iter().filter(|l| !l.is_empty()).collect()
}

fn is_exact_version(s: &str) -> bool {
    let p: Vec<&str> = s.split('.').collect();
    p.len() == 3
        && p.iter()
            .all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
}

/// True for `<name>@sha256:` followed by exactly 64 lowercase hex characters.
fn is_digest_ref(image: &str) -> bool {
    match image.split_once("@sha256:") {
        Some((name, hex)) => {
            !name.is_empty()
                && hex.len() == 64
                && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        }
        None => false,
    }
}

/// The image of the first FROM line, without `--platform`.
fn base_image(lines: &[String]) -> Option<String> {
    let from = lines.iter().find(|l| l.starts_with("FROM "))?;
    from.split_whitespace()
        .skip(1)
        .find(|t| !t.starts_with("--"))
        .map(str::to_string)
}

fn from_has_arm64(lines: &[String]) -> bool {
    lines
        .iter()
        .any(|l| l.starts_with("FROM ") && l.contains("--platform=linux/arm64"))
}

fn args(lines: &[String]) -> HashMap<String, String> {
    lines
        .iter()
        .filter_map(|l| l.strip_prefix("ARG "))
        .filter_map(|a| a.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

fn installs_package(lines: &[String], pkg: &str) -> bool {
    lines
        .iter()
        .any(|l| l.contains("apt-get install") && l.split_whitespace().any(|t| t == pkg))
}

/// The shell commands of the RUN lines: split at `&&`, `;` and `|`.
fn commands(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|l| l.strip_prefix("RUN "))
        .flat_map(|l| {
            l.replace("&&", "|")
                .replace(';', "|")
                .split('|')
                .map(|c| c.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|c| !c.is_empty())
        .collect()
}

/// The package argument of a `cargo [+toolchain] install ...` command, if it is one.
fn cargo_install_target(cmd: &str) -> Option<String> {
    let toks: Vec<&str> = cmd.split_whitespace().collect();
    if toks.first() != Some(&"cargo") {
        return None;
    }
    let i = toks.iter().position(|t| *t == "install")?;
    toks[i + 1..]
        .iter()
        .find(|t| !t.starts_with('-'))
        .map(|t| t.to_string())
}

/// `cargo install` with `--locked` and `cargo-deny@${CARGO_DENY_VERSION}` (or a literal X.Y.Z).
fn is_pinned_deny_install(cmd: &str, arg_version: &str) -> bool {
    let cmd = cmd.strip_prefix("RUN ").unwrap_or(cmd);
    match cargo_install_target(cmd) {
        Some(t) => {
            t.strip_prefix("cargo-deny@").is_some_and(|v| {
                v == "${CARGO_DENY_VERSION}" || (v == arg_version && is_exact_version(v))
            }) && cmd.split_whitespace().any(|x| x == "--locked")
        }
        None => false,
    }
}

/// Install commands that use `latest`/`lts`, or a `cargo install` without a `@version` pin.
fn unpinned_install_lines(lines: &[String]) -> Vec<String> {
    commands(lines)
        .into_iter()
        .filter(|c| {
            let lower = c.to_lowercase();
            let words_hit = (lower.contains("install") || lower.starts_with("curl"))
                && lower
                    .split(|ch: char| !ch.is_alphanumeric())
                    .any(|t| t == "latest" || t == "lts");
            let cargo_hit = cargo_install_target(c).is_some_and(|t| !t.contains('@'));
            words_hit || cargo_hit
        })
        .collect()
}

fn dockerfile() -> Vec<String> {
    logical_lines(&read(".devcontainer/Dockerfile"))
}

// ---- unit tests of the pure checks on the failing examples (AC-07) ----

#[test]
fn ac07_digest_form_examples() {
    let hex = "a".repeat(64);
    assert!(is_digest_ref(&format!(
        "mcr.microsoft.com/devcontainers/base:ubuntu-24.04@sha256:{hex}"
    )));
    assert!(!is_digest_ref(
        "mcr.microsoft.com/devcontainers/base:ubuntu-24.04"
    ));
    assert!(!is_digest_ref(&format!("x@sha256:{}", "A".repeat(64))));
    assert!(!is_digest_ref("x@sha256:abc"));
}

#[test]
fn ac07_exact_version_examples() {
    assert!(is_exact_version("26.15.1"));
    for bad in ["lts", "latest", "24", "24.1", "1.2.3.4", "${X}"] {
        assert!(!is_exact_version(bad), "{bad}");
    }
}

#[test]
fn ac07_cargo_deny_install_examples() {
    assert!(is_pinned_deny_install(
        "RUN cargo install --locked cargo-deny@${CARGO_DENY_VERSION}",
        "0.22.3"
    ));
    assert!(is_pinned_deny_install(
        "RUN cargo +stable install --locked cargo-deny@0.22.3",
        "0.22.3"
    ));
    assert!(!is_pinned_deny_install(
        "RUN cargo install cargo-deny",
        "0.22.3"
    ));
    assert!(!is_pinned_deny_install(
        "RUN cargo install cargo-deny@0.22.3",
        "0.22.3"
    ));
    assert!(!is_pinned_deny_install(
        "RUN cargo install --locked cargo-deny@latest",
        "0.22.3"
    ));
}

#[test]
fn ac07_unpinned_install_examples() {
    let l = |s: &str| vec![s.to_string()];
    assert!(!unpinned_install_lines(&l("RUN npm install -g pnpm@latest")).is_empty());
    assert!(!unpinned_install_lines(&l("RUN cargo install cargo-deny")).is_empty());
    assert!(!unpinned_install_lines(&l("RUN curl https://x/lts/node.tar")).is_empty());
    assert!(unpinned_install_lines(&l("RUN npm install -g pnpm@${PNPM_VERSION}")).is_empty());
    assert!(
        unpinned_install_lines(&l(
            "RUN cargo install --locked cargo-deny@${CARGO_DENY_VERSION}"
        ))
        .is_empty()
    );
}

#[test]
fn ac07_package_and_platform_examples() {
    let ok = vec!["RUN apt-get install -y clang-23 libwebkit2gtk-4.1-dev".to_string()];
    assert!(installs_package(&ok, "clang-23"));
    assert!(!installs_package(&ok, "clang"));
    assert!(!installs_package(&ok, "llvm-23"));
    assert!(from_has_arm64(&[
        "FROM --platform=linux/arm64 x".to_string()
    ]));
    assert!(!from_has_arm64(&["FROM x".to_string()]));
}

// ---- checks of the real files ----

#[test]
fn ac07_devcontainer_json_names_dockerfile_and_platform() {
    let v: serde_json::Value = serde_json::from_str(&read(".devcontainer/devcontainer.json"))
        .expect("devcontainer.json is plain JSON");
    assert_eq!(v["build"]["dockerfile"], "Dockerfile");
    let opts = v["build"]["options"].as_array().expect("build.options");
    assert!(opts.iter().any(|o| o == "--platform=linux/arm64"));
}

#[test]
fn ac07_thr03_base_image_pinned_by_digest_for_arm64() {
    let lines = dockerfile();
    assert!(from_has_arm64(&lines), "FROM must state linux/arm64");
    let img = base_image(&lines).expect("FROM line");
    assert!(
        img.starts_with("mcr.microsoft.com/devcontainers/base:ubuntu-24.04@"),
        "{img}"
    );
    assert!(is_digest_ref(&img), "{img}");
}

#[test]
fn ac07_llvm_clang_23_and_webkit_installed() {
    let lines = dockerfile();
    for p in [
        "llvm-23",
        "llvm-23-dev",
        "clang-23",
        "libwebkit2gtk-4.1-dev",
    ] {
        assert!(installs_package(&lines, p), "{p} not installed");
    }
    assert!(lines.iter().any(|l| l.contains("llvm-config-23")));
    assert!(
        lines
            .iter()
            .any(|l| l.contains("clang-23") && l.contains("update-alternatives"))
    );
}

#[test]
fn ac07_tool_args_are_exact_versions() {
    let a = args(&dockerfile());
    for k in ["NODE_VERSION", "PNPM_VERSION", "CARGO_DENY_VERSION"] {
        let v = a.get(k).unwrap_or_else(|| panic!("ARG {k} missing"));
        assert!(is_exact_version(v), "{k}={v}");
    }
}

#[test]
fn ac07_node_pnpm_cargo_deny_use_the_args() {
    let lines = dockerfile();
    let a = args(&lines);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("node-v${NODE_VERSION}-linux-arm64"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("npm install -g pnpm@${PNPM_VERSION}"))
    );
    assert!(
        commands(&lines)
            .iter()
            .any(|c| is_pinned_deny_install(c, &a["CARGO_DENY_VERSION"]))
    );
}

#[test]
fn ac07_rust_through_rustup_without_default_toolchain() {
    let lines = dockerfile();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("rustup") && l.contains("--default-toolchain none"))
    );
}

#[test]
fn ac07_no_unpinned_install_line() {
    let bad = unpinned_install_lines(&dockerfile());
    assert!(bad.is_empty(), "unpinned install lines: {bad:?}");
}
