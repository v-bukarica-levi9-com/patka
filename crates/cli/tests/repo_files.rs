//! Repository-level checks: workspace layout, toolchain pin, lockfile, gate commands in the docs (AC-01, AC-04, AC-18).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod common;
use common::{is_exact_version, workspace_packages, workspace_root};

const CRATES: [&str; 11] = [
    "model", "validate", "render", "interp", "codegen", "contract", "testgen", "verify",
    "evidence", "agent", "cli",
];

#[test]
fn ac04_is_exact_version_examples() {
    assert!(is_exact_version("1.100.1"));
    assert!(!is_exact_version("stable"));
    assert!(!is_exact_version("1.NN"));
    assert!(!is_exact_version("nightly-2026-12-01"));
    assert!(!is_exact_version("1.100"));
    assert!(!is_exact_version("1.2.3.4"));
}

#[test]
fn ac01_workspace_members_are_the_eleven_crates() {
    let root = workspace_root();
    let packages = workspace_packages();
    let member_count = packages.len();
    let mut names: Vec<String> = packages
        .iter()
        .map(|p| {
            let name = p["name"].as_str().unwrap().to_string();
            let manifest = PathBuf::from(p["manifest_path"].as_str().unwrap());
            assert_eq!(manifest, root.join("crates").join(&name).join("Cargo.toml"));
            name
        })
        .collect();
    names.sort();
    let mut expected: Vec<String> = CRATES.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(names, expected);
    assert_eq!(member_count, 11);
}

#[test]
fn ac01_ac04_workspace_builds_locked_and_lockfile_unchanged() {
    let root = workspace_root();
    let lock = root.join("Cargo.lock");
    let before = fs::read(&lock).expect("Cargo.lock exists");
    let dir = std::env::temp_dir().join(format!("alg-repo-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let out = Command::new(env!("CARGO"))
        .args([
            "build",
            "--locked",
            "--workspace",
            "--offline",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&dir)
        .output()
        .unwrap();
    let after = fs::read(&lock).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(before, after, "Cargo.lock changed");
}

#[test]
fn ac04_toolchain_is_pinned_with_components() {
    let root = workspace_root();
    let text = fs::read_to_string(root.join("rust-toolchain.toml")).unwrap();
    let v: toml::Table = text.parse().unwrap();
    let tc = v["toolchain"].as_table().unwrap();
    assert!(is_exact_version(tc["channel"].as_str().unwrap()));
    let comps: Vec<&str> = tc["components"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    assert!(comps.contains(&"rustfmt") && comps.contains(&"clippy"));
    assert!(root.join("Cargo.lock").is_file());
}

/// AC-04, THR-02: plain `cargo test` writes a missing Cargo.lock, so the file
/// existing proves nothing; git must track it.
#[test]
fn ac04_lockfile_is_tracked_by_git() {
    let out = Command::new("git")
        .args(["ls-files", "--error-unmatch", "Cargo.lock"])
        .current_dir(workspace_root())
        .output()
        .expect("git is needed to check that Cargo.lock is tracked, but it could not be run");
    assert!(
        out.status.success(),
        "Cargo.lock is not tracked by git: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ac16_cli_builds_binary_alg_and_readme_names_it() {
    let root = workspace_root();
    let text = fs::read_to_string(root.join("crates/cli/Cargo.toml")).unwrap();
    let v: toml::Table = text.parse().unwrap();
    let bins = v["bin"].as_array().unwrap();
    assert!(bins.iter().any(|b| b["name"].as_str() == Some("alg")));
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("`alg`"));
    assert!(readme.contains("cargo run -p cli -- --version"));
}

// ---- AC-18: the docs show the locked gate commands ----

/// A text line with its 1-based line number.
type Numbered = (usize, String);

const GATES: [&str; 4] = [
    "cargo fmt --check",
    "cargo clippy --all-targets --locked -- -D warnings",
    "cargo test --locked",
    "cargo deny check",
];

/// The lines of every fenced ```sh block.
fn readme_sh_blocks(text: &str) -> Vec<Numbered> {
    let mut out = Vec::new();
    let mut inside = false;
    for (i, line) in text.lines().enumerate() {
        if inside {
            if line.trim_end() == "```" {
                inside = false;
            } else {
                out.push((i + 1, line.to_string()));
            }
        } else if line.trim_end() == "```sh" {
            inside = true;
        }
    }
    out
}

/// The lines of the first `sh` block after the heading `## Run the tests`.
fn readme_run_tests_block(text: &str) -> Vec<Numbered> {
    let Some(h) = text
        .lines()
        .position(|l| l.trim_end() == "## Run the tests")
    else {
        return Vec::new();
    };
    let rest: String = text.lines().skip(h + 1).map(|l| format!("{l}\n")).collect();
    let mut block: Vec<Numbered> = Vec::new();
    for (n, line) in readme_sh_blocks(&rest) {
        let n = n + h + 1;
        // Lines of one block are consecutive; a gap means the next block began.
        if block.last().is_some_and(|last| n != last.0 + 1) {
            break;
        }
        block.push((n, line));
    }
    block
}

/// The items of the first numbered list after `marker`, one pair of backticks removed.
fn numbered_list_after(text: &str, marker: &str) -> Vec<Numbered> {
    let mut items = Vec::new();
    let mut seen = false;
    for (i, line) in text.lines().enumerate() {
        if !seen {
            seen = line.contains(marker);
            continue;
        }
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        let is_item = digits > 0 && line[digits..].starts_with(". ");
        if is_item {
            let t = line[digits + 2..].trim();
            let t = t
                .strip_prefix('`')
                .and_then(|s| s.strip_suffix('`'))
                .unwrap_or(t);
            items.push((i + 1, t.to_string()));
        } else if !items.is_empty() {
            break;
        }
    }
    items
}

/// A line without its `#` comment and trailing whitespace.
fn command_of(line: &str) -> &str {
    line.split('#').next().unwrap_or("").trim()
}

/// Ok when the four gates each appear as a whole line, in order.
fn gate_order_ok(lines: &[Numbered]) -> Result<(), String> {
    let mut last = 0;
    for gate in GATES {
        let Some(at) = lines.iter().position(|(_, l)| command_of(l) == gate) else {
            return Err(format!("gate missing: {gate}"));
        };
        if at < last {
            return Err(format!("gate out of order: {gate}"));
        }
        last = at;
    }
    Ok(())
}

/// Lines whose command is `cargo build`, `cargo clippy` or `cargo test` without `--locked`.
fn unlocked_cargo(lines: &[Numbered]) -> Vec<Numbered> {
    lines
        .iter()
        .filter(|(_, l)| {
            let words: Vec<&str> = command_of(l).split_whitespace().collect();
            let cargo_args = words.iter().position(|w| *w == "--").unwrap_or(words.len());
            words.len() > 1
                && words[0] == "cargo"
                && ["build", "clippy", "test"].contains(&words[1])
                && !words[..cargo_args].contains(&"--locked")
        })
        .cloned()
        .collect()
}

fn numbered(lines: &[&str]) -> Vec<Numbered> {
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| (i + 1, l.to_string()))
        .collect()
}

#[test]
fn ac18_gate_order_examples() {
    let good = numbered(&[
        "cargo fmt --check",
        "cargo clippy --all-targets --locked -- -D warnings",
        "cargo test --locked   ",
        "cargo deny check",
        "cargo test -p cli --release --locked --test e2e     # end-to-end",
    ]);
    assert_eq!(gate_order_ok(&good), Ok(()));
    let swapped = numbered(&[
        "cargo fmt --check",
        "cargo test --locked",
        "cargo clippy --all-targets --locked -- -D warnings",
        "cargo deny check",
    ]);
    assert_eq!(
        gate_order_ok(&swapped),
        Err("gate out of order: cargo test --locked".to_string())
    );
    let no_deny = numbered(&[
        "cargo fmt --check",
        "cargo clippy --all-targets --locked -- -D warnings",
        "cargo test --locked",
    ]);
    assert_eq!(
        gate_order_ok(&no_deny),
        Err("gate missing: cargo deny check".to_string())
    );
    let unlocked = numbered(&[
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --locked",
        "cargo deny check",
    ]);
    assert_eq!(
        gate_order_ok(&unlocked),
        Err("gate missing: cargo clippy --all-targets --locked -- -D warnings".to_string())
    );
}

#[test]
fn ac18_unlocked_cargo_examples() {
    let lines = numbered(&[
        "cargo test",
        "cargo clippy --all-targets -- -D warnings",
        "cargo build",
        "cargo test -p cli --release --locked --test e2e     # comment",
        "cargo run -p cli -- --version",
        "cargo build --locked",
        "cargo fmt --check",
    ]);
    let bad: Vec<usize> = unlocked_cargo(&lines).iter().map(|(n, _)| *n).collect();
    assert_eq!(bad, vec![1, 2, 3]);
}

#[test]
fn ac18_block_and_list_extraction() {
    let md = "intro\n```sh\ncargo a\n```\n## Run the tests\n\n```sh\ncargo fmt --check\ncargo test\n```\n```sh\nlater\n```\n";
    assert_eq!(readme_sh_blocks(md).len(), 4);
    assert_eq!(
        readme_run_tests_block(md),
        vec![
            (8, "cargo fmt --check".to_string()),
            (9, "cargo test".to_string())
        ]
    );
    let doc = "**Local development.** text:\n1. `cargo build --locked`\n2. `pnpm lint` (x)\n3. plain\n\nafter\n4. no\n";
    assert_eq!(
        numbered_list_after(doc, "**Local development.**"),
        vec![
            (2, "cargo build --locked".to_string()),
            (3, "`pnpm lint` (x)".to_string()),
            (4, "plain".to_string()),
        ]
    );
}

#[test]
fn ac18_docs_show_the_locked_gate_commands() {
    let root = workspace_root();
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let arch = fs::read_to_string(root.join("architecture.md")).unwrap();
    let tests_block = readme_run_tests_block(&readme);
    let list = numbered_list_after(&arch, "**Local development.**");
    let mut problems = Vec::new();
    for (file, lines) in [("README.md", &tests_block), ("architecture.md", &list)] {
        if let Err(e) = gate_order_ok(lines) {
            problems.push(format!("{file}: {e}"));
        }
    }
    for (n, l) in unlocked_cargo(&readme_sh_blocks(&readme)) {
        problems.push(format!(
            "README.md:{n}: {} without --locked",
            command_of(&l)
        ));
    }
    for (n, l) in unlocked_cargo(&list) {
        problems.push(format!(
            "architecture.md:{n}: {} without --locked",
            command_of(&l)
        ));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
