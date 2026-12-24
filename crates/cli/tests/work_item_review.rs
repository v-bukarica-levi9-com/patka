//! Tests for the work item review (`docs/work-item-review.md`): parsers for the roadmap rows and
//! the system spec, a builder of a valid document, and the section check (AC-01, AC-02, AC-04).
//! Std only (A-05). The tests read files and never write them.
// Later checks of the same file reuse these items; some are not called yet.
#![allow(dead_code)]

mod common;

use std::collections::BTreeMap;
use std::path::Path;

/// One roadmap row, from the front matter of `.factory9/roadmap/<id>-<feature>.md`.
struct Row {
    id: String,
    feature: String,
    depends_on: Vec<String>,
    acs: Vec<String>,
}

const MAX_CRITERIA: usize = 12;

const ENV_ITEMS: [&str; 8] = [
    "Node.js and pnpm",
    "LLVM and clang",
    "wasm runtime",
    "memory for a default build",
    "network beyond github.com and index.crates.io",
    "display for a desktop or browser test",
    "macOS ARM64 machine",
    "Windows x86_64 machine with MSVC Build Tools and Windows SDK",
];

fn front_value<'a>(front: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key}:");
    front
        .lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .map(str::trim)
}

/// The items of an inline list `[a, "b"]`, without quotes.
fn list_items(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_row(text: &str) -> Row {
    let front = text
        .strip_prefix("---\n")
        .and_then(|t| t.split("\n---").next())
        .expect("roadmap row without front matter");
    let get = |k: &str| front_value(front, k).unwrap_or_else(|| panic!("front matter has no {k}"));
    Row {
        id: get("id").trim_matches('"').to_string(),
        feature: get("feature").to_string(),
        depends_on: list_items(get("depends_on")),
        acs: list_items(get("acs")),
    }
}

/// The rows 002..=030 of the roadmap, sorted by id. Panics when there are none (A-04).
fn load_rows(root: &Path) -> Vec<Row> {
    let dir = root.join(".factory9/roadmap");
    let mut rows: Vec<Row> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .map(|p| parse_row(&std::fs::read_to_string(p).unwrap()))
        .filter(|r| ("002"..="030").contains(&r.id.as_str()))
        .collect();
    assert!(!rows.is_empty(), "no roadmap rows 002..030 found");
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    rows
}

/// AC-04: the line `- **<id>**` plus the following lines that start with exactly two spaces and
/// `- `, until the next `- **AC-` line or a line starting `#`. 1 when there is no such item.
fn criterion_count(spec: &str, id: &str) -> usize {
    let head = format!("- **{id}**");
    let mut lines = spec.lines().skip_while(|l| !l.starts_with(&head));
    assert!(lines.next().is_some(), "{id} is not in the spec");
    let items = lines
        .take_while(|l| !l.starts_with("- **AC-") && !l.starts_with('#'))
        .filter(|l| l.starts_with("  - "))
        .count();
    items.max(1)
}

fn size_count(spec: &str, acs: &[String]) -> usize {
    acs.iter().map(|id| criterion_count(spec, id)).sum()
}

/// `(id, feature, body)` of each `## <3 digits> <feature>` section, up to the next `## `.
fn sections(doc: &str) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    let mut open = false;
    for line in doc.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            open = false;
            let (id, feature) = h.split_once(' ').unwrap_or((h, ""));
            if id.len() == 3 && id.bytes().all(|b| b.is_ascii_digit()) {
                out.push((id.to_string(), feature.trim().to_string(), String::new()));
                open = true;
            }
        } else if open {
            let body = &mut out.last_mut().unwrap().2;
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// The text after the line start `**<label>**:`, up to the next line that starts with `**`.
fn part<'a>(body: &'a str, label: &str) -> Option<&'a str> {
    let marker = format!("**{label}**:");
    let mut start = None;
    let mut pos = 0;
    for line in body.split_inclusive('\n') {
        match start {
            None if line.starts_with(&marker) => start = Some(pos + marker.len()),
            Some(s) if line.starts_with("**") => return Some(body[s..pos].trim()),
            _ => {}
        }
        pos += line.len();
    }
    start.map(|s| body[s..].trim())
}

/// AC-01, AC-02: one section per row with the row's feature, and no other row-like section.
fn check_sections(doc: &str, rows: &[Row]) -> Vec<String> {
    let found = sections(doc);
    let mut errs = Vec::new();
    for (id, _, _) in &found {
        if !rows.iter().any(|r| &r.id == id) {
            errs.push(format!("section {id} is not a roadmap row 002..030"));
        }
    }
    for row in rows {
        let mine: Vec<_> = found.iter().filter(|s| s.0 == row.id).collect();
        match mine.len() {
            0 => errs.push(format!(
                "row {} has no section in docs/work-item-review.md",
                row.id
            )),
            1 => {}
            _ => errs.push(format!("row {} has a section twice", row.id)),
        }
        if mine.iter().any(|s| s.1 != row.feature) {
            errs.push(format!(
                "row {} has a section with a feature other than {}",
                row.id, row.feature
            ));
        }
    }
    errs
}

fn check_review(doc: &str, rows: &[Row], _spec: &str) -> Vec<String> {
    check_sections(doc, rows)
}

/// Rows in order: dependencies first, ties by id.
fn ordered(rows: &[Row]) -> Vec<&Row> {
    let mut done: Vec<&Row> = Vec::new();
    while done.len() < rows.len() {
        let next = rows
            .iter()
            .filter(|r| !done.iter().any(|d| d.id == r.id))
            .find(|r| {
                r.depends_on
                    .iter()
                    .all(|d| done.iter().any(|x| &x.id == d) || !rows.iter().any(|x| &x.id == d))
            })
            .expect("dependency cycle in the rows");
        done.push(next);
    }
    done
}

fn section_text(row: &Row, spec: &str) -> String {
    let n = size_count(spec, &row.acs);
    let fits = n <= MAX_CRITERIA;
    let size = if fits {
        format!("{n}, fits.")
    } else {
        format!(
            "{n}, does not fit.\nParts: part one has the first criteria, part two the rest, and depends_on {}.",
            row.depends_on.join(", ")
        )
    };
    let deps = if row.depends_on.is_empty() {
        "none".to_string()
    } else {
        row.depends_on.join(", ")
    };
    let tail = if fits {
        "ready\n"
    } else {
        "change before running\n\n```\npart one\n```\n\n```\npart two\n```\n"
    };
    format!(
        "## {} {}\n\n**Size**: {size}\n\n**Must not**:\n- Must not change other files.\n\n\
         **Depends on**: {deps}\n\n**Environment needs**: none beyond the Dev Container gates\n\n\
         **Already on main**: nothing.\n\n**Verdict**: {tail}\n",
        row.id, row.feature
    )
}

/// A complete valid document for the rows and the spec text.
fn valid_doc(rows: &[Row], spec: &str) -> String {
    let mut doc = String::from("# Work item review\n\n## Summary\n\n");
    doc.push_str("| Order | Row | Feature | Verdict |\n|---|---|---|---|\n");
    for (i, r) in ordered(rows).iter().enumerate() {
        let fits = size_count(spec, &r.acs) <= MAX_CRITERIA;
        let verdict = if fits {
            "ready"
        } else {
            "change before running"
        };
        doc.push_str(&format!(
            "| {} | {} | {} | {verdict} |\n",
            i + 1,
            r.id,
            r.feature
        ));
    }
    doc.push_str("\n## Environment today\n\n");
    for item in ENV_ITEMS {
        doc.push_str(&format!("- {item}: no. Source: test\n"));
    }
    doc.push('\n');
    for r in rows {
        doc.push_str(&section_text(r, spec));
    }
    doc
}

fn row(id: &str, feature: &str, deps: &[&str], acs: &[&str]) -> Row {
    let own = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    Row {
        id: id.into(),
        feature: feature.into(),
        depends_on: own(deps),
        acs: own(acs),
    }
}

fn synthetic() -> (Vec<Row>, String) {
    let rows = vec![
        row("002", "alpha", &["001"], &["AC-01"]),
        row("011", "beta", &["002"], &["AC-02"]),
        row("017", "gamma", &["011"], &["AC-03"]),
    ];
    let mut spec = String::from("# Spec\n\n- **AC-01** one\n- **AC-02** many\n");
    for i in 0..13 {
        spec.push_str(&format!("  - item {i}\n"));
    }
    spec.push_str("- **AC-03** none\n");
    (rows, spec)
}

fn without_section(doc: &str, id: &str) -> String {
    let marker = format!("## {id} ");
    let start = doc.find(&marker).unwrap();
    let end = doc[start + 3..]
        .find("\n## ")
        .map_or(doc.len(), |e| start + 3 + e + 1);
    format!("{}{}", &doc[..start], &doc[end..])
}

fn has_msg(errs: &[String], needle: &[&str]) -> bool {
    errs.iter().any(|e| needle.iter().all(|n| e.contains(n)))
}

#[test]
fn valid_doc_passes() {
    let (rows, spec) = synthetic();
    let doc = valid_doc(&rows, &spec);
    assert_eq!(check_review(&doc, &rows, &spec), Vec::<String>::new());
    // The table puts dependencies first.
    assert!(doc.find("| 1 | 002 |").is_some() && doc.contains("| 3 | 017 |"));
}

#[test]
fn ac01_missing_section_names_id() {
    let (rows, spec) = synthetic();
    let doc = without_section(&valid_doc(&rows, &spec), "017");
    let errs = check_review(&doc, &rows, &spec);
    assert!(
        has_msg(
            &errs,
            &["row 017 has no section in docs/work-item-review.md"]
        ),
        "{errs:?}"
    );
}

#[test]
fn ac01_twice_names_id() {
    let (rows, spec) = synthetic();
    let doc = valid_doc(&rows, &spec);
    let doc = format!("{doc}{}", section_text(&rows[1], &spec));
    let errs = check_review(&doc, &rows, &spec);
    assert!(has_msg(&errs, &["011", "twice"]), "{errs:?}");
}

#[test]
fn ac01_wrong_feature_names_id() {
    let (rows, spec) = synthetic();
    let doc = valid_doc(&rows, &spec).replace("## 011 beta", "## 011 betta");
    let errs = check_review(&doc, &rows, &spec);
    assert!(has_msg(&errs, &["011"]), "{errs:?}");
}

#[test]
fn ac02_removed_017_section_fails() {
    let (rows, spec) = synthetic();
    let doc = without_section(&valid_doc(&rows, &spec), "017");
    assert!(has_msg(&check_review(&doc, &rows, &spec), &["017"]));
}

#[test]
fn ac02_rows_outside_002_030_fail() {
    let (rows, spec) = synthetic();
    for id in ["001", "031"] {
        let doc = format!(
            "{}## {id} extra\n\n**Size**: 1, fits.\n",
            valid_doc(&rows, &spec)
        );
        let errs = check_review(&doc, &rows, &spec);
        assert!(has_msg(&errs, &[id]), "{id}: {errs:?}");
    }
}

#[test]
fn ac04_size_count_rule() {
    let spec = "\
# Heading
- **AC-01** list
  - a
  - b
    continuation line
  Aggregation: not a list item
  - c
- **AC-02** none
- **AC-03** stops at a heading
  - x
## Next heading
  - y
- **AC-04** last
  - z
";
    let one = |id: &str| size_count(spec, &[id.to_string()]);
    assert_eq!(
        one("AC-01"),
        3,
        "list items; indented non-list line not counted"
    );
    assert_eq!(one("AC-02"), 1, "no items counts 1");
    assert_eq!(one("AC-03"), 1, "stops at a heading");
    assert_eq!(one("AC-04"), 1);
    let all: Vec<String> = ["AC-01", "AC-02", "AC-03"].map(String::from).to_vec();
    assert_eq!(size_count(spec, &all), 5);
}

#[test]
fn ac04_real_spec_counts() {
    let root = common::workspace_root();
    let rows = load_rows(&root);
    assert_eq!(rows.len(), 29);
    assert_eq!(rows[0].id, "002");
    assert_eq!(rows[28].id, "030");
    let spec = std::fs::read_to_string(root.join(".factory9/system-spec.md")).unwrap();
    let counts: BTreeMap<&str, usize> = rows
        .iter()
        .map(|r| (r.id.as_str(), size_count(&spec, &r.acs)))
        .collect();
    assert_eq!(counts["002"], 8);
    assert_eq!(counts["011"], 21);
}

#[test]
fn part_reads_the_text_after_a_label() {
    let body = "**Size**: 8, fits.\n\n**Must not**:\n- Must not x.\n\n**Verdict**: ready\n";
    assert_eq!(part(body, "Size"), Some("8, fits."));
    assert_eq!(part(body, "Must not"), Some("- Must not x."));
    assert_eq!(part(body, "Verdict"), Some("ready"));
    assert_eq!(part(body, "Needs"), None);
}
