//! Dev Container definition checks (AC-07, THR-03, WS-09). Reads files only.

use std::collections::HashMap;
use std::fs;

mod common;
use common::is_exact_version;

fn read(rel: &str) -> String {
    fs::read_to_string(common::workspace_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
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

// ---- Rust toolchain used inside the image (AC-07, THR-03) ----

/// The toolchain names a command line selects: `rustup toolchain install|uninstall <x>`,
/// `rustup install <x>`, `rustup default <x>`, `cargo +<x> ...` and `--default-toolchain <x>`.
/// `none` is not a toolchain.
fn toolchain_refs(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for c in commands(lines) {
        let t: Vec<&str> = c.split_whitespace().collect();
        let after = |n: usize| t.get(n).filter(|x| !x.starts_with('-')).copied();
        if t.first() == Some(&"rustup") {
            let name = match (t.get(1).copied(), t.get(2).copied()) {
                (Some("toolchain"), Some("install" | "uninstall")) => after(3),
                (Some("install" | "default"), _) => after(2),
                _ => None,
            };
            out.extend(name.map(str::to_string));
        }
        if t.first() == Some(&"cargo") {
            out.extend(
                t.get(1)
                    .and_then(|x| x.strip_prefix('+'))
                    .map(str::to_string),
            );
        }
        for (i, w) in t.iter().enumerate() {
            if *w == "--default-toolchain" {
                out.extend(t.get(i + 1).map(|x| x.to_string()));
            } else if let Some(v) = w.strip_prefix("--default-toolchain=") {
                out.push(v.to_string());
            }
        }
    }
    out.retain(|n| n != "none");
    out
}

/// Every toolchain name that is not exactly the pin.
fn bad_toolchain_refs(lines: &[String], pin: &str) -> Vec<String> {
    toolchain_refs(lines)
        .into_iter()
        .filter(|n| n != pin)
        .collect()
}

fn run_lines(cmd: &str) -> Vec<String> {
    vec![format!("RUN {cmd}")]
}

#[test]
fn ac07_toolchain_ref_examples_fail() {
    for cmd in [
        "rustup toolchain install stable --profile minimal",
        "cargo +stable install --locked cargo-deny@0.22.3",
        "rustup default stable",
        "rustup default nightly",
        "rustup toolchain uninstall stable",
        "rustup install nightly-2026-01-01",
        "cargo +1.99.0 install --locked cargo-deny@0.22.3",
        "curl x | sh -s -- -y --default-toolchain beta",
    ] {
        assert!(
            !bad_toolchain_refs(&run_lines(cmd), "1.100.1").is_empty(),
            "{cmd}"
        );
    }
}

#[test]
fn ac07_toolchain_ref_examples_pass() {
    for cmd in [
        "cargo +1.100.1 install --locked cargo-deny@0.22.3",
        "rustup default 1.100.1",
        "rustup install 1.100.1",
        "curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal",
        "curl x | sh -s -- -y --default-toolchain none --profile minimal",
        "cargo install --locked cargo-deny@0.22.3",
    ] {
        assert!(
            bad_toolchain_refs(&run_lines(cmd), "1.100.1").is_empty(),
            "{cmd}"
        );
    }
}

fn toolchain_pin() -> String {
    let v: toml::Table = read("rust-toolchain.toml").parse().expect("toml");
    v["toolchain"]["channel"]
        .as_str()
        .expect("[toolchain] channel")
        .to_string()
}

/// Split a `COPY`/`ADD` line into (keyword, `--` flags, operands). None for any other line.
fn copy_parts(line: &str) -> Option<(&str, Vec<&str>, Vec<&str>)> {
    let keyword = ["COPY", "ADD"]
        .into_iter()
        .find(|k| line.strip_prefix(k).is_some_and(|r| r.starts_with(' ')))?;
    let (flags, operands) = line[keyword.len()..]
        .split_whitespace()
        .partition(|x| x.starts_with("--"));
    Some((keyword, flags, operands))
}

/// The folder a `COPY ... rust-toolchain.toml <dir>/rust-toolchain.toml` puts the file in.
fn copied_toolchain_dir(lines: &[String]) -> Option<String> {
    lines.iter().find_map(|l| {
        let (keyword, _, t) = copy_parts(l)?;
        let (src, dst) = (t.first()?, t.last()?);
        (keyword == "COPY" && *src == "rust-toolchain.toml")
            .then(|| {
                dst.trim_end_matches("rust-toolchain.toml")
                    .trim_end_matches('/')
            })
            .filter(|d| !d.is_empty())
            .map(str::to_string)
    })
}

/// True when the cargo-deny install uses the pin: `cargo +<pin>`, or it runs in `dir`
/// (a `cd dir` before it in the same RUN, or a WORKDIR to it).
fn deny_install_uses_pin(lines: &[String], pin: &str, version_arg: &str) -> bool {
    let dir = copied_toolchain_dir(lines);
    let mut workdir: Option<String> = None;
    for l in lines {
        if let Some(w) = l.strip_prefix("WORKDIR ") {
            workdir = Some(w.trim().to_string());
        }
        let Some(run) = l.strip_prefix("RUN ") else {
            continue;
        };
        let mut cwd = workdir.clone();
        for c in commands(&[format!("RUN {run}")]) {
            if let Some(d) = c.strip_prefix("cd ") {
                cwd = Some(d.trim().to_string());
            } else if is_pinned_deny_install(&c, version_arg) {
                let plus = c.split_whitespace().nth(1) == Some(&format!("+{pin}")[..]);
                if plus || (dir.is_some() && cwd == dir) {
                    return true;
                }
            }
        }
    }
    false
}

#[test]
fn ac07_deny_install_pin_examples() {
    let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let copy = "COPY --chown=vscode rust-toolchain.toml /tmp/t/rust-toolchain.toml";
    let inst = "cargo install --locked cargo-deny@${CARGO_DENY_VERSION}";
    let ok = l(&[copy, &format!("RUN cd /tmp/t && {inst}")]);
    assert!(deny_install_uses_pin(&ok, "1.100.1", "0.22.3"));
    let ok = l(&[copy, "WORKDIR /tmp/t", &format!("RUN {inst}")]);
    assert!(deny_install_uses_pin(&ok, "1.100.1", "0.22.3"));
    let ok = l(&[&format!("RUN cargo +1.100.1 {}", &inst[6..])]);
    assert!(deny_install_uses_pin(&ok, "1.100.1", "0.22.3"));
    assert!(!deny_install_uses_pin(
        &l(&[copy, &format!("RUN {inst}")]),
        "1.100.1",
        "0.22.3"
    ));
    assert!(!deny_install_uses_pin(
        &l(&[copy, &format!("RUN cd /other && {inst}")]),
        "1.100.1",
        "0.22.3"
    ));
    assert!(!deny_install_uses_pin(
        &l(&[&format!("RUN cd /tmp/t && {inst}")]),
        "1.100.1",
        "0.22.3"
    ));
}

#[test]
fn ac07_thr03_dockerfile_uses_only_the_pinned_rust_toolchain() {
    let pin = toolchain_pin();
    assert!(is_exact_version(&pin), "{pin}");
    let lines = dockerfile();
    let bad = bad_toolchain_refs(&lines, &pin);
    assert!(bad.is_empty(), "toolchain refs that are not {pin}: {bad:?}");
    let a = args(&lines);
    assert!(
        deny_install_uses_pin(&lines, &pin, &a["CARGO_DENY_VERSION"]),
        "cargo-deny must be built with the toolchain {pin}"
    );
    if copied_toolchain_dir(&lines).is_some() {
        let v: serde_json::Value = serde_json::from_str(&read(".devcontainer/devcontainer.json"))
            .expect("devcontainer.json is plain JSON");
        assert_eq!(v["build"]["context"], "..");
    }
}

// ---- the root .dockerignore keeps the build context small (WS-09) ----

/// Pattern lines of an ignore file: trimmed of spaces and `\r`, without blank and `#` lines.
fn ignore_patterns(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim_matches(|c| c == ' ' || c == '\r'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// AC-01: the first pattern is `*`, every later one starts with `!`.
fn ignore_shape_problems(patterns: &[String]) -> Vec<String> {
    let Some(first) = patterns.first() else {
        return vec![".dockerignore has no patterns".to_string()];
    };
    let mut out = Vec::new();
    if first != "*" {
        out.push("first pattern is not *".to_string());
    }
    for (i, p) in patterns.iter().enumerate().skip(1) {
        if !p.starts_with('!') {
            out.push(format!("pattern {} {p} does not start with !", i + 1));
        }
    }
    out
}

/// AC-02: the context sources of the `COPY`/`ADD` lines (shell form, not `--from=`).
fn context_sources(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|l| copy_parts(l))
        .filter(|(_, flags, _)| !flags.iter().any(|f| f.starts_with("--from=")))
        .flat_map(|(_, _, ops)| {
            let n = ops.len().saturating_sub(1);
            ops.into_iter()
                .take(n)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The (missing, extra) `!<source>` lines, compared as sets after the leading `*`.
fn ignore_mismatch(patterns: &[String], sources: &[String]) -> (Vec<String>, Vec<String>) {
    let have: std::collections::BTreeSet<&str> =
        patterns.iter().skip(1).map(String::as_str).collect();
    let want: Vec<String> = sources.iter().map(|s| format!("!{s}")).collect();
    let missing = want
        .iter()
        .filter(|w| !have.contains(w.as_str()))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let extra = have
        .into_iter()
        .filter(|h| !want.iter().any(|w| w == h))
        .map(str::to_string)
        .collect();
    (missing, extra)
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn ws09_ignore_shape_examples() {
    let shape = |t: &str| ignore_shape_problems(&ignore_patterns(t));
    for ok in [
        "*\n!rust-toolchain.toml\n",
        "*\n!rust-toolchain.toml\n!ide/.node-version\n",
        "# only the toolchain pin\n\n*\n!rust-toolchain.toml\n",
        "*\r\n!rust-toolchain.toml\r\n",
        "*\n",
    ] {
        assert!(shape(ok).is_empty(), "{ok:?}: {:?}", shape(ok));
    }
    assert_eq!(shape("target\n.git\n")[0], "first pattern is not *");
    assert_eq!(
        shape("!rust-toolchain.toml\n*\n"),
        [
            "first pattern is not *",
            "pattern 2 * does not start with !"
        ]
    );
    assert_eq!(
        shape("*\n!rust-toolchain.toml\nnode_modules\n"),
        ["pattern 3 node_modules does not start with !"]
    );
    assert_eq!(shape("# c\n\n"), [".dockerignore has no patterns"]);
}

#[test]
fn ws09_context_sources_examples() {
    let src = |l: &[&str]| context_sources(&strs(l));
    let today = "COPY --chown=vscode rust-toolchain.toml /tmp/alg-toolchain/rust-toolchain.toml";
    assert_eq!(src(&[today]), ["rust-toolchain.toml"]);
    assert_eq!(
        src(&[today, "COPY ide/.node-version /tmp/n"]),
        ["rust-toolchain.toml", "ide/.node-version"]
    );
    assert!(src(&["COPY --from=builder /out/x /x"]).is_empty());
    assert_eq!(src(&["ADD a.txt b.txt /dst/"]), ["a.txt", "b.txt"]);
    assert!(src(&["RUN echo COPY a b", "FROM x"]).is_empty());
}

#[test]
fn ws09_ignore_mismatch_examples() {
    let today = "COPY --chown=vscode rust-toolchain.toml /tmp/alg-toolchain/rust-toolchain.toml";
    let check = |lines: &[&str], pats: &[&str]| {
        ignore_mismatch(&strs(pats), &context_sources(&strs(lines)))
    };
    let none = Vec::<String>::new();
    let base = ["*", "!rust-toolchain.toml"];
    assert_eq!(check(&[today], &base), (none.clone(), none.clone()));
    assert_eq!(
        check(&[today, "COPY ide/.node-version /tmp/n"], &base),
        (strs(&["!ide/.node-version"]), none.clone())
    );
    assert_eq!(
        check(&[today], &["*", "!rust-toolchain.toml", "!Cargo.lock"]),
        (none.clone(), strs(&["!Cargo.lock"]))
    );
    assert_eq!(
        check(&[today, "COPY --from=builder /out/x /x"], &base),
        (none.clone(), none.clone())
    );
    assert_eq!(
        check(&["ADD a.txt b.txt /dst/"], &["*", "!b.txt", "!a.txt"]),
        (none.clone(), none.clone())
    );
    assert_eq!(check(&["RUN true"], &["*"]), (none.clone(), none));
}

fn dockerignore_patterns() -> Vec<String> {
    ignore_patterns(&read(".dockerignore"))
}

#[test]
fn ws09_dockerignore_shape() {
    let bad = ignore_shape_problems(&dockerignore_patterns());
    assert!(bad.is_empty(), ".dockerignore shape: {bad:?}");
}

#[test]
fn ws09_dockerignore_matches_dockerfile_copies() {
    let (missing, extra) =
        ignore_mismatch(&dockerignore_patterns(), &context_sources(&dockerfile()));
    assert!(
        missing.is_empty() && extra.is_empty(),
        ".dockerignore missing {missing:?}, extra {extra:?}"
    );
}

#[test]
fn ws09_build_context_is_root() {
    let v: serde_json::Value = serde_json::from_str(&read(".devcontainer/devcontainer.json"))
        .expect("devcontainer.json is plain JSON");
    assert_eq!(v["build"]["context"], "..");
    assert_eq!(v["build"]["dockerfile"], "Dockerfile");
}
