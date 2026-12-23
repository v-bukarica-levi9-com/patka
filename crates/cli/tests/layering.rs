//! Layering test (AC-02) and source check (AC-03) of the workspace.
//! Uses only `serde_json` and `std`.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const CORE: [&str; 10] = [
    "model", "validate", "render", "interp", "codegen", "contract", "testgen", "verify",
    "evidence", "agent",
];

/// Copied from the "Layer rules" table of `/specs/architecture.md` (Rust crates only).
/// (crate, crates it may use in the workspace)
const RULES: [(&str, &[&str]); 13] = [
    ("model", &[]),
    ("validate", &["model"]),
    ("render", &["model"]),
    ("interp", &["model"]),
    ("contract", &["model"]),
    ("codegen", &["model", "validate"]),
    ("testgen", &["model", "validate", "contract"]),
    (
        "verify",
        &["model", "validate", "interp", "contract", "testgen"],
    ),
    ("evidence", &["model", "verify"]),
    ("agent", &["model", "validate", "render", "contract"]),
    ("cli", &CORE),
    ("wasm", &["model", "validate", "render"]),
    ("app", &CORE),
];

fn allowed(krate: &str) -> Option<&'static [&'static str]> {
    RULES.iter().find(|(n, _)| *n == krate).map(|(_, a)| *a)
}

/// One message per edge `(from, to, kind)` the table does not allow, and one per crate with no row.
fn check(edges: &[(&str, &str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    let mut unknown = BTreeSet::new();
    for &(from, to, kind) in edges {
        for name in [from, to] {
            if allowed(name).is_none() {
                unknown.insert(name);
            }
        }
        let Some(ok) = allowed(from) else { continue };
        if ok.contains(&to) {
            continue;
        }
        let msg = if from == "app" && to == "cli" {
            "`app` may never use `cli`".to_string()
        } else if to == "cli" {
            format!("no crate may use `cli`, found in `{from}`")
        } else if ok.is_empty() {
            format!("`{from}` may use nothing in the workspace, found `{to}`")
        } else {
            format!("`{from}` may not use `{to}`")
        };
        out.push(format!("{msg} ({kind}-dependency)"));
    }
    out.extend(
        unknown
            .into_iter()
            .map(|n| format!("`{n}` has no row in the Layer rules table")),
    );
    out
}

fn missing_rows(members: &[String]) -> Vec<String> {
    members
        .iter()
        .filter(|m| allowed(m).is_none())
        .map(|m| format!("`{m}` has no row in the Layer rules table"))
        .collect()
}

/// The member names and the (from, to, kind) edges whose `to` is a member.
/// Dependencies on crates outside the workspace are not edges; a missing `kind` is `normal`.
fn internal_edges(packages: &[serde_json::Value]) -> (Vec<String>, Vec<(String, String, String)>) {
    let names: Vec<String> = packages
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();
    let mut edges = Vec::new();
    for p in packages {
        for d in p["dependencies"].as_array().unwrap() {
            let dn = d["name"].as_str().unwrap();
            if names.iter().any(|n| n == dn) {
                let kind = d["kind"].as_str().unwrap_or("normal");
                edges.push((
                    p["name"].as_str().unwrap().to_string(),
                    dn.to_string(),
                    kind.to_string(),
                ));
            }
        }
    }
    (names, edges)
}

/// AC-02: the real workspace follows the table.
#[test]
fn ac02_workspace_follows_layer_rules() {
    let (members, edges) = internal_edges(&common::workspace_packages());
    let refs: Vec<(&str, &str, &str)> = edges
        .iter()
        .map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str()))
        .collect();
    let mut found = check(&refs);
    found.extend(missing_rows(&members));
    found.sort();
    found.dedup();
    assert!(found.is_empty(), "layering violations: {found:#?}");
}

/// Removes comments, keeps newlines (so line numbers stay). Does not skip string literals (A-15).
fn strip_comments(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let (mut i, mut depth) = (0, 0usize);
    while i < c.len() {
        let two = (c[i], c.get(i + 1).copied());
        if depth > 0 {
            if two == ('/', Some('*')) {
                depth += 1;
                i += 2;
            } else if two == ('*', Some('/')) {
                depth -= 1;
                i += 2;
            } else {
                if c[i] == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
        } else if two == ('/', Some('*')) {
            depth = 1;
            i += 2;
        } else if two == ('/', Some('/')) {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// One `<path>:<line>: std::fs` finding per forbidden text outside comments.
fn find_forbidden(path: &str, src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (n, line) in strip_comments(src).lines().enumerate() {
        for word in ["std::fs", "std::process", "std::net"] {
            if line.contains(word) {
                out.push(format!("{path}:{}: {word}", n + 1));
            }
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// AC-03: the real sources of model, validate and render.
#[test]
fn ac03_core_sources_have_no_fs_process_net() {
    let mut findings = Vec::new();
    for krate in ["model", "validate", "render"] {
        let mut files = Vec::new();
        rust_files(
            &common::workspace_root()
                .join("crates")
                .join(krate)
                .join("src"),
            &mut files,
        );
        assert!(!files.is_empty(), "no sources found for {krate}");
        files.sort();
        for f in files {
            let rel = f
                .strip_prefix(common::workspace_root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            findings.extend(find_forbidden(&rel, &std::fs::read_to_string(&f).unwrap()));
        }
    }
    assert!(findings.is_empty(), "forbidden std use: {findings:#?}");
}

#[cfg(test)]
mod unit {
    use super::*;

    fn n(e: &[(&str, &str, &str)]) -> usize {
        check(e).len()
    }
    fn has(e: &[(&str, &str, &str)], text: &str) -> bool {
        check(e).iter().any(|m| m.contains(text))
    }

    #[test]
    fn ac02_allowed_pass() {
        assert_eq!(
            n(&[
                ("validate", "model", "normal"),
                ("cli", "model", "normal"),
                ("cli", "validate", "normal")
            ]),
            0
        );
        assert_eq!(
            n(&[
                ("wasm", "model", "normal"),
                ("wasm", "validate", "normal"),
                ("wasm", "render", "normal")
            ]),
            0
        );
        assert_eq!(n(&[("app", "verify", "normal")]), 0);
    }

    #[test]
    fn ac02_forbidden_messages() {
        assert!(has(
            &[("model", "validate", "normal")],
            "`model` may use nothing in the workspace, found `validate`"
        ));
        assert!(has(
            &[("interp", "codegen", "normal")],
            "`interp` may not use `codegen`"
        ));
        assert!(has(
            &[("codegen", "interp", "normal")],
            "`codegen` may not use `interp`"
        ));
        assert!(has(
            &[("contract", "interp", "normal")],
            "`contract` may not use `interp`"
        ));
        assert!(has(
            &[("verify", "cli", "normal")],
            "no crate may use `cli`, found in `verify`"
        ));
        assert!(has(
            &[("testgen", "cli", "dev")],
            "no crate may use `cli`, found in `testgen` (dev-dependency)"
        ));
        assert!(has(
            &[("app", "cli", "normal")],
            "`app` may never use `cli`"
        ));
        assert!(has(
            &[("wasm", "interp", "normal")],
            "`wasm` may not use `interp`"
        ));
    }

    #[test]
    fn ac02_dev_and_build_kinds_are_checked() {
        assert_eq!(n(&[("interp", "codegen", "dev")]), 1);
        assert_eq!(n(&[("interp", "codegen", "build")]), 1);
    }

    fn pkg(name: &str, deps: &[(&str, Option<&str>)]) -> serde_json::Value {
        let deps: Vec<_> = deps
            .iter()
            .map(|(n, k)| serde_json::json!({ "name": n, "kind": k }))
            .collect();
        serde_json::json!({ "name": name, "dependencies": deps })
    }

    #[test]
    fn ac02_external_crates_are_not_edges() {
        let packages = [
            pkg("verify", &[("serde", None), ("model", None)]),
            pkg("model", &[]),
        ];
        let (members, edges) = internal_edges(&packages);
        assert_eq!(members, ["verify", "model"]);
        assert_eq!(
            edges,
            [(
                "verify".to_string(),
                "model".to_string(),
                "normal".to_string()
            )]
        );
        let refs: Vec<(&str, &str, &str)> = edges
            .iter()
            .map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str()))
            .collect();
        assert!(check(&refs).is_empty());
    }

    #[test]
    fn ac02_dev_dependency_between_members_is_kept() {
        let packages = [pkg("interp", &[("model", Some("dev"))]), pkg("model", &[])];
        let (_, edges) = internal_edges(&packages);
        assert_eq!(
            edges,
            [("interp".to_string(), "model".to_string(), "dev".to_string())]
        );
    }

    #[test]
    fn ac01_twelfth_crate_has_no_row() {
        assert!(has(
            &[("foo", "model", "normal")],
            "`foo` has no row in the Layer rules table"
        ));
        assert_eq!(
            missing_rows(&["foo".to_string(), "model".to_string()]).len(),
            1
        );
    }

    #[test]
    fn ac03_strip_comments_keeps_lines() {
        assert_eq!(strip_comments("a // x\nb /* y\nz */ c"), "a \nb \n c");
        assert_eq!(strip_comments("/* a /* b */ std::fs */ ok"), " ok");
    }

    fn f(src: &str) -> Vec<String> {
        find_forbidden("crates/model/src/lib.rs", src)
    }

    #[test]
    fn ac03_examples() {
        assert!(f("pub mod output;").is_empty());
        assert_eq!(
            f("use std::fs::read;"),
            ["crates/model/src/lib.rs:1: std::fs"]
        );
        assert_eq!(
            find_forbidden("crates/render/src/x.rs", "\nstd::process::exit(1)"),
            ["crates/render/src/x.rs:2: std::process"]
        );
        assert_eq!(
            find_forbidden("crates/validate/src/lib.rs", "use std::net::TcpStream;").len(),
            1
        );
        assert!(f("/// Unlike std::fs, this never touches disk.").is_empty());
        assert!(f("//! std::net").is_empty());
        assert!(f("let x = 1; // not std::net").is_empty());
        assert!(f("/* std::process */ pub fn f() {}").is_empty());
        assert_eq!(f("let s = \"std::fs\";").len(), 1);
    }
}
