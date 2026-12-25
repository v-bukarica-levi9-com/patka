//! Repository-level checks: workspace layout, toolchain pin, lockfile, gate commands in the docs (AC-01, AC-04, AC-18),
//! unique decision ids in `.factory9/decisions/`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod common;
use common::{
    GATES, Numbered, is_exact_version, readme_sh_blocks, workspace_packages, workspace_root,
};

const CRATES: [&str; 12] = [
    "model", "validate", "render", "interp", "codegen", "contract", "testgen", "verify",
    "evidence", "agent", "cli", "site",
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
fn ac01_workspace_members_are_the_twelve_crates() {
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
    assert_eq!(member_count, 12);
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

// ---- decision ids (WS-15) ----

const DECISIONS_DIR: &str = ".factory9/decisions";

/// Lines of the front matter: between a first line `---` and the next line `---`.
fn front_matter(text: &str) -> Option<Vec<&str>> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut block = Vec::new();
    for line in lines {
        if line.trim_end() == "---" {
            return Some(block);
        }
        block.push(line);
    }
    None
}

/// Unquotes a YAML scalar: `'..'` (with `''`), `".."` or plain text.
fn unquote(value: &str) -> String {
    let v = value.trim();
    let mut chars = v.chars();
    match chars.next() {
        Some('\'') => {
            let mut out = String::new();
            let mut it = chars.peekable();
            while let Some(c) = it.next() {
                if c == '\'' {
                    if it.peek() == Some(&'\'') {
                        it.next();
                        out.push('\'');
                    } else {
                        break;
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
        Some('"') => {
            let mut out = String::new();
            let mut it = chars;
            while let Some(c) = it.next() {
                match c {
                    '\\' => out.extend(it.next()),
                    '"' => break,
                    _ => out.push(c),
                }
            }
            out
        }
        _ => v.to_string(),
    }
}

/// Splits the inside of a flow mapping on top-level commas. A quote opens only at the
/// start of a token (after `{`, `,` or the key's `:`).
fn flow_tokens(inner: &str) -> Vec<String> {
    let mut tokens = vec![String::new()];
    let (mut depth, mut at_start, mut seen_colon) = (0usize, true, false);
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        let cur = tokens.last_mut().unwrap();
        if at_start && (c == '\'' || c == '"') {
            cur.push(c);
            while let Some(q) = chars.next() {
                cur.push(q);
                if c == '"' && q == '\\' {
                    cur.extend(chars.next());
                } else if q == c {
                    if c == '\'' && chars.peek() == Some(&'\'') {
                        cur.extend(chars.next());
                    } else {
                        break;
                    }
                }
            }
            at_start = false;
            continue;
        }
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                tokens.push(String::new());
                (at_start, seen_colon) = (true, false);
                continue;
            }
            _ => {}
        }
        cur.push(c);
        if c == ':' && depth == 0 && !seen_colon {
            seen_colon = true;
            at_start = true;
        } else if !c.is_whitespace() {
            at_start = false;
        }
    }
    tokens
}

fn raw_id(block: &[&str]) -> Option<String> {
    let first = block.iter().find(|l| !l.trim().is_empty())?;
    if first.trim_start().starts_with('{') {
        let joined = block.join(" ");
        let inner = joined.trim().strip_prefix('{')?;
        let inner = inner.trim_end().strip_suffix('}').unwrap_or(inner);
        return flow_tokens(inner).iter().find_map(|t| {
            let (key, value) = t.split_once(':')?;
            (unquote(key) == "id").then(|| unquote(value))
        });
    }
    block
        .iter()
        .find_map(|l| l.strip_prefix("id:").map(unquote))
}

#[derive(Debug, PartialEq)]
enum IdError {
    Missing,
    NotANumber(String),
}

fn decision_id(text: &str) -> Result<u32, IdError> {
    let block = front_matter(text).ok_or(IdError::Missing)?;
    let value = raw_id(&block).ok_or(IdError::Missing)?;
    let digits = value.strip_prefix("D-").unwrap_or("");
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(IdError::NotANumber(value));
    }
    digits.parse().map_err(|_| IdError::NotANumber(value))
}

/// One pass over (path, text) pairs: the number of ids read, or one failure with every problem.
fn check_decision_ids(files: &[(String, String)]) -> Result<usize, String> {
    let mut problems = Vec::new();
    let mut by_id: std::collections::BTreeMap<u32, Vec<&str>> = Default::default();
    let mut read = 0;
    for (path, text) in files {
        match decision_id(text) {
            Ok(n) => {
                read += 1;
                by_id.entry(n).or_default().push(path);
            }
            Err(IdError::Missing) => problems.push(format!("no decision id in {path}")),
            Err(IdError::NotANumber(v)) => {
                problems.push(format!("decision id \"{v}\" in {path} is not D-<number>"));
            }
        }
    }
    for (n, mut paths) in by_id {
        if paths.len() > 1 {
            paths.sort();
            problems.push(format!(
                "duplicate decision id D-{n:02}: {}",
                paths.join(", ")
            ));
        }
    }
    if problems.is_empty() {
        Ok(read)
    } else {
        Err(problems.join("\n"))
    }
}

fn only_md(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter(|n| n.ends_with(".md"))
        .map(|n| n.to_string())
        .collect()
}

fn decision_files() -> Vec<String> {
    let dir = workspace_root().join(DECISIONS_DIR);
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("decisions folder exists")
        .map(|e| e.expect("directory entry"))
        .filter(|e| e.file_type().expect("file type").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    only_md(&refs)
        .into_iter()
        .map(|n| format!("{DECISIONS_DIR}/{n}"))
        .collect()
}

fn files_of(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(n, t)| (format!("{DECISIONS_DIR}/{n}"), format!("---\n{t}\n---\n")))
        .collect()
}

fn p(name: &str) -> String {
    format!("{DECISIONS_DIR}/{name}")
}

#[test]
fn decision_ids_are_unique() {
    // AC-01
    let paths = decision_files();
    let files: Vec<(String, String)> = paths
        .iter()
        .map(|p| {
            (
                p.clone(),
                fs::read_to_string(workspace_root().join(p)).expect("readable"),
            )
        })
        .collect();
    let read = check_decision_ids(&files).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(read, paths.len());
    assert!(read > 0, "no *.md file in {DECISIONS_DIR}/: 0 ids read");
}

#[test]
fn decision_ids_duplicate_examples() {
    // AC-02
    let dup = |rows: &[(&str, &str)], want: &str| {
        assert_eq!(check_decision_ids(&files_of(rows)), Err(want.to_string()));
    };
    dup(
        &[("d-77-a.md", "id: D-77"), ("d-77-b.md", "id: D-77")],
        &format!(
            "duplicate decision id D-77: {}, {}",
            p("d-77-a.md"),
            p("d-77-b.md")
        ),
    );
    dup(
        &[
            ("d-70-a.md", "{id: D-70, title: a}"),
            ("d-70-b.md", "{id: D-70, title: b}"),
        ],
        &format!(
            "duplicate decision id D-70: {}, {}",
            p("d-70-a.md"),
            p("d-70-b.md")
        ),
    );
    dup(
        &[
            ("d-78-x.md", "id: D-78"),
            ("d-78-y.md", "{id: D-78, title: Doctor and setup}"),
        ],
        &format!(
            "duplicate decision id D-78: {}, {}",
            p("d-78-x.md"),
            p("d-78-y.md")
        ),
    );
    dup(
        &[
            ("d-01-a.md", "id: \"D-01\""),
            ("d-01-b.md", "{id: 'D-01', title: b}"),
        ],
        &format!(
            "duplicate decision id D-01: {}, {}",
            p("d-01-a.md"),
            p("d-01-b.md")
        ),
    );
    dup(
        &[("d-07-a.md", "id: D-07"), ("d-7-b.md", "id: D-7")],
        &format!(
            "duplicate decision id D-07: {}, {}",
            p("d-07-a.md"),
            p("d-7-b.md")
        ),
    );
    dup(
        &[("d-80-z.md", "id: D-77"), ("d-77-a.md", "id: D-77")],
        &format!(
            "duplicate decision id D-77: {}, {}",
            p("d-77-a.md"),
            p("d-80-z.md")
        ),
    );
    assert_eq!(
        check_decision_ids(&files_of(&[
            ("d-77-a.md", "id: D-77"),
            ("d-78-a.md", "id: D-78")
        ])),
        Ok(2)
    );
    assert_eq!(
        check_decision_ids(&files_of(&[
            ("d-77-a.md", "id: D-77"),
            ("d-77-b.md", "id: D-770")
        ])),
        Ok(2)
    );
    assert_eq!(check_decision_ids(&[]), Ok(0));
}

#[test]
fn decision_ids_several_duplicates_one_failure() {
    // AC-03
    let files = files_of(&[
        ("d-79-a.md", "id: D-79"),
        ("d-77-c.md", "id: D-77"),
        ("d-79-b.md", "id: D-79"),
        ("d-77-a.md", "id: D-77"),
        ("d-77-b.md", "id: D-77"),
    ]);
    let want = format!(
        "duplicate decision id D-77: {}, {}, {}\nduplicate decision id D-79: {}, {}",
        p("d-77-a.md"),
        p("d-77-b.md"),
        p("d-77-c.md"),
        p("d-79-a.md"),
        p("d-79-b.md")
    );
    assert_eq!(check_decision_ids(&files), Err(want));
}

#[test]
fn decision_id_read_only_from_front_matter() {
    // AC-04
    let rows = [
        (
            "---\n{title: 'Rename, id: D-05 later', id: D-71, status: decided}\n---",
            Ok(71),
        ),
        (
            "---\n{id: D-72, title: The gate run inside a container built from it, decision: 'It''s fine'}\n---",
            Ok(72),
        ),
        (
            "---\nid: D-03\ndecision: \"See id: D-02\"\n---\n\n# D-03 ...",
            Ok(3),
        ),
        ("---\ntitle: \"x\"\nid: D-04\n---", Ok(4)),
        ("---\ntitle: \"x\"\n---\n\nid: D-09", Err(IdError::Missing)),
    ];
    for (text, want) in rows {
        assert_eq!(decision_id(text), want, "{text}");
    }
}

#[test]
fn decision_ids_unreadable_examples() {
    // AC-05
    let one = |name: &str, text: &str, want: String| {
        let files = vec![(p(name), text.to_string())];
        assert_eq!(check_decision_ids(&files), Err(want), "{text}");
    };
    one(
        "d-90-a.md",
        "# D-90 Title",
        format!("no decision id in {}", p("d-90-a.md")),
    );
    one(
        "d-91-a.md",
        "---\nid: D-91\n",
        format!("no decision id in {}", p("d-91-a.md")),
    );
    one(
        "d-92-a.md",
        "---\ntitle: \"x\"\n---",
        format!("no decision id in {}", p("d-92-a.md")),
    );
    one(
        "d-93-a.md",
        "---\nid: D-9a\n---",
        format!(
            "decision id \"D-9a\" in {} is not D-<number>",
            p("d-93-a.md")
        ),
    );
    one(
        "d-94-a.md",
        "---\nid: \"\"\n---",
        format!("decision id \"\" in {} is not D-<number>", p("d-94-a.md")),
    );
    let bad =
        |name: &str, id: &str| format!("decision id \"{id}\" in {} is not D-<number>", p(name));
    let max = vec![(p("d-97-a.md"), "---\nid: D-4294967295\n---".to_string())];
    assert_eq!(check_decision_ids(&max), Ok(1));
    assert_eq!(decision_id("---\nid: D-4294967295\n---"), Ok(4294967295));
    one(
        "d-98-a.md",
        "---\nid: D-4294967296\n---",
        bad("d-98-a.md", "D-4294967296"),
    );
    one(
        "d-99-a.md",
        "---\nid: D-99999999999\n---",
        bad("d-99-a.md", "D-99999999999"),
    );
    let mut files = files_of(&[("d-77-a.md", "id: D-77"), ("d-77-b.md", "id: D-77")]);
    files.push((p("d-95-a.md"), "# none".to_string()));
    let want = format!(
        "no decision id in {}\nduplicate decision id D-77: {}, {}",
        p("d-95-a.md"),
        p("d-77-a.md"),
        p("d-77-b.md")
    );
    assert_eq!(check_decision_ids(&files), Err(want));
}

#[test]
fn decision_files_only_md() {
    // AC-05
    assert_eq!(
        only_md(&["d-01-a.md", "notes.txt", "d-02-b.md"]),
        vec!["d-01-a.md", "d-02-b.md"]
    );
}
