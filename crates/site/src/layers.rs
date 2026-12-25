//! The layer rules read from the Layer rules table of `architecture.md`.

#![allow(dead_code)] // read by the page builders of later tasks

use crate::error::Errors;

const FILE: &str = "architecture.md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CrateRow {
    pub layer: String,
    /// The folder name under `crates/`.
    pub name: String,
    /// 1-based line of the row in `architecture.md`.
    pub line: usize,
}

/// Reads the crate rows and the may-use arrows (from, to), sorted.
pub(crate) fn parse(architecture_md: &str) -> (Vec<CrateRow>, Vec<(String, String)>) {
    let mut rows: Vec<CrateRow> = Vec::new();
    let mut arrows: Vec<(String, String)> = Vec::new();
    let mut in_section = false;
    for (i, line) in architecture_md.lines().enumerate() {
        if line.starts_with("## ") {
            in_section = line.trim() == "## Layer rules";
            continue;
        }
        if !in_section || !line.trim_start().starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() != 3 {
            continue;
        }
        let Some(name) = crate_name(cells[1]) else {
            continue;
        };
        for to in targets(cells[2], &rows) {
            arrows.push((name.clone(), to));
        }
        rows.push(CrateRow {
            layer: cells[0].to_string(),
            name,
            line: i + 1,
        });
    }
    arrows.sort();
    arrows.dedup();
    (rows, arrows)
}

/// `` `crates/wasm/` `` gives `wasm`; anything else gives `None`.
fn crate_name(folders: &str) -> Option<String> {
    let inner = folders.strip_prefix('`')?.strip_suffix('`')?;
    if inner.contains('`') {
        return None;
    }
    let name = inner.strip_prefix("crates/")?.trim_end_matches('/');
    (!name.is_empty() && !name.contains('/')).then(|| name.to_string())
}

fn targets(may_use: &str, above: &[CrateRow]) -> Vec<String> {
    let list = may_use.split(';').next().unwrap_or("").trim();
    match list {
        "nothing in the workspace" => Vec::new(),
        "every crate above" => above.iter().map(|r| r.name.clone()).collect(),
        "every core crate above" => {
            let pos = |n: &str| above.iter().position(|r| r.name == n);
            match (pos("model"), pos("agent")) {
                (Some(a), Some(b)) if a <= b => {
                    above[a..=b].iter().map(|r| r.name.clone()).collect()
                }
                _ => Vec::new(),
            }
        }
        _ => list
            .split(',')
            .map(|s| s.trim().trim_matches('`').to_string())
            .filter(|s| !s.is_empty())
            .collect(),
    }
}

/// Checks that crate rows and model elements (id, path) agree.
pub(crate) fn check_crates(
    rows: &[CrateRow],
    elements: &[(String, Option<String>)],
    errs: &mut Errors,
) {
    for r in rows {
        if !elements.iter().any(|(id, _)| *id == r.name) {
            errs.push(
                FILE,
                None,
                format!(
                    "crate '{}' has no element in docs/architecture-model.toml",
                    r.name
                ),
            );
        }
    }
    for (_, path) in elements {
        let Some(rest) = path.as_deref().and_then(|p| p.strip_prefix("crates/")) else {
            continue;
        };
        let name = rest.split('/').next().unwrap_or("");
        if !name.is_empty() && !rows.iter().any(|r| r.name == name) {
            errs.push(
                FILE,
                None,
                format!("crate '{name}' has no row in the Layer rules table"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real() -> (Vec<CrateRow>, Vec<(String, String)>) {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../architecture.md");
        parse(&std::fs::read_to_string(p).unwrap())
    }

    fn from(arrows: &[(String, String)], f: &str) -> Vec<String> {
        arrows
            .iter()
            .filter(|a| a.0 == f)
            .map(|a| a.1.clone())
            .collect()
    }

    const CORE: [&str; 10] = [
        "agent", "codegen", "contract", "evidence", "interp", "model", "render", "testgen",
        "validate", "verify",
    ];

    #[test]
    fn ac09_real_table_has_14_crate_rows_and_no_ide_row() {
        let (rows, _) = real();
        assert_eq!(rows.len(), 14);
        for n in ["wasm", "app", "site"] {
            assert!(rows.iter().any(|r| r.name == n), "{n}");
        }
        assert!(rows.iter().all(|r| !r.name.starts_with("ide")));
    }

    #[test]
    fn ac09_real_arrows() {
        let (_, arrows) = real();
        let has = |a: &str, b: &str| arrows.contains(&(a.to_string(), b.to_string()));
        assert!(has("codegen", "validate"));
        assert!(!has("codegen", "interp"));
        for f in ["cli", "app"] {
            let mut got = from(&arrows, f);
            got.sort();
            assert_eq!(got, CORE, "{f}");
        }
        assert!(from(&arrows, "site").is_empty());
        assert!(!has("app", "cli") && !has("app", "wasm"));
        let mut sorted = arrows.clone();
        sorted.sort();
        assert_eq!(arrows, sorted);
    }

    #[test]
    fn ac09_check_crates_reports_both_directions() {
        let (rows, _) = parse(
            "## Layer rules\n\n| Layer | Folders | May use |\n|---|---|---|\n\
             | Browser core | `crates/wasm/` | model |\n\
             | IDE state | `ide/src/state/` | generated |\n",
        );
        assert_eq!(rows.len(), 1);
        let mut errs = Errors::default();
        check_crates(
            &rows,
            &[("foo".into(), Some("crates/foo/".into()))],
            &mut errs,
        );
        let lines: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(
            lines,
            [
                "architecture.md: crate 'foo' has no row in the Layer rules table",
                "architecture.md: crate 'wasm' has no element in docs/architecture-model.toml",
            ]
        );
    }

    #[test]
    fn ac09_ide_row_without_element_gives_no_error() {
        let (rows, _) = parse(
            "## Layer rules\n| Layer | Folders | May use |\n|---|---|---|\n| IDE | `ide/src/state/` | core |\n",
        );
        let mut errs = Errors::default();
        check_crates(&rows, &[], &mut errs);
        assert_eq!(errs.len(), 0);
    }
}
