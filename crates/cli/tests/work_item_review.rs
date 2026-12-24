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

const PARTS: [&str; 6] = [
    "Size",
    "Must not",
    "Depends on",
    "Environment needs",
    "Already on main",
    "Verdict",
];

/// The labelled parts of a section body, read line by line outside fenced blocks.
struct Layout {
    /// Labels in the order they appear (`Needs` included).
    labels: Vec<String>,
    /// The text of the `**Verdict**:` line after the label.
    verdict: Option<String>,
    /// Non-blank lines after the verdict line that are outside fenced blocks, without `**Needs**:`.
    stray: Vec<String>,
    /// `**Needs**:` lines after the verdict line.
    needs: usize,
    /// Fenced blocks after the verdict line.
    blocks: usize,
    /// A fenced block that is never closed.
    open_fence: bool,
}

fn layout(body: &str) -> Layout {
    let mut l = Layout {
        labels: Vec::new(),
        verdict: None,
        stray: Vec::new(),
        needs: 0,
        blocks: 0,
        open_fence: false,
    };
    for line in body.lines() {
        if line.starts_with("```") {
            if l.verdict.is_some() && !l.open_fence {
                l.blocks += 1;
            }
            l.open_fence = !l.open_fence;
            continue;
        }
        if l.open_fence {
            continue;
        }
        let label = line
            .strip_prefix("**")
            .and_then(|r| r.split_once("**:"))
            .map(|(name, rest)| (name, rest.trim()));
        match label {
            Some(("Verdict", v)) if l.verdict.is_none() => {
                l.labels.push("Verdict".into());
                l.verdict = Some(v.to_string());
            }
            Some(("Needs", _)) if l.verdict.is_some() => l.needs += 1,
            Some((name, _)) => l.labels.push(name.to_string()),
            None if l.verdict.is_some() && !line.trim().is_empty() => l.stray.push(line.into()),
            None => {}
        }
    }
    l
}

fn verdict_tail_errors(id: &str, l: &Layout, verdict: &str, must_have_block: bool) -> Vec<String> {
    let mut errs = Vec::new();
    let mut add = |m: &str| errs.push(format!("row {id}: {m}"));
    if l.open_fence {
        add("a fenced block after the verdict is not closed");
    }
    if !l.stray.is_empty() {
        add("text other than fenced blocks and `**Needs**:` after the verdict");
    }
    match verdict {
        "ready" if l.blocks > 0 || l.needs > 0 => add("verdict ready has text after it"),
        "change before running" if l.blocks == 0 => {
            add("change before running has no fenced block")
        }
        "change before running" if l.needs > 0 => add("change before running has a Needs line"),
        "blocked" if l.needs != 1 => add("blocked needs exactly one `**Needs**:` line"),
        "blocked" if must_have_block && l.blocks == 0 => {
            add("blocked and does not fit: no fenced block with replacement text")
        }
        _ => {}
    }
    errs
}

/// AC-03: the six parts once each in order, the verdict value and what follows it.
fn check_layout(doc: &str, rows: &[Row], spec: &str) -> Vec<String> {
    let mut errs = Vec::new();
    for (id, _, body) in sections(doc) {
        let l = layout(&body);
        let parts: Vec<&str> = l.labels.iter().map(String::as_str).collect();
        if parts != PARTS {
            errs.push(format!(
                "row {id}: the parts are {parts:?}, not {PARTS:?} in this order with the verdict last"
            ));
            continue;
        }
        let verdict = l.verdict.clone().unwrap_or_default();
        if !["ready", "change before running", "blocked"].contains(&verdict.as_str()) {
            errs.push(format!(
                "row {id}: verdict `{verdict}` is not one of the three"
            ));
            continue;
        }
        let no_fit = rows
            .iter()
            .find(|r| r.id == id)
            .is_some_and(|r| size_count(spec, &r.acs) > MAX_CRITERIA);
        errs.extend(verdict_tail_errors(&id, &l, &verdict, no_fit));
    }
    errs
}

/// AC-04: the written count, the fits word, and what a row that does not fit needs.
fn check_size(doc: &str, rows: &[Row], spec: &str) -> Vec<String> {
    let mut errs = Vec::new();
    for (id, _, body) in sections(doc) {
        let (Some(row), Some(size)) = (rows.iter().find(|r| r.id == id), part(&body, "Size"))
        else {
            continue;
        };
        let computed = size_count(spec, &row.acs);
        let written = size.split_once(", ").and_then(|(n, rest)| {
            let n = n.parse::<usize>().ok()?;
            let word = if rest.starts_with("does not fit") {
                false
            } else if rest.starts_with("fits") {
                true
            } else {
                return None;
            };
            Some((n, word))
        });
        let Some((n, fits)) = written else {
            errs.push(format!(
                "row {id}: Size must start `<n>, fits` or `<n>, does not fit`"
            ));
            continue;
        };
        if n != computed {
            errs.push(format!(
                "row {id}: Size is written {n}, computed {computed}"
            ));
        }
        if fits != (n <= MAX_CRITERIA) {
            let why = if fits {
                "is more than"
            } else {
                "is not more than"
            };
            errs.push(format!(
                "row {id}: Size {n} {why} {MAX_CRITERIA}, so the fits word is wrong"
            ));
        }
        if !fits || computed > MAX_CRITERIA {
            let l = layout(&body);
            if l.verdict.as_deref() == Some("ready") || l.blocks < 2 {
                errs.push(format!(
                    "row {id}: does not fit, so the verdict is not ready and at least two fenced blocks follow it"
                ));
            }
        }
    }
    errs
}

/// AC-05: at least one `- Must not ` line in the Must not part.
fn check_must_not(doc: &str) -> Vec<String> {
    sections(doc)
        .into_iter()
        .filter(|(_, _, body)| {
            !part(body, "Must not").is_some_and(|p| p.lines().any(|l| l.starts_with("- Must not ")))
        })
        .map(|(id, _, _)| format!("row {id}: the Must not part has no line starting `- Must not `"))
        .collect()
}

fn check_review(doc: &str, rows: &[Row], spec: &str) -> Vec<String> {
    let mut errs = check_sections(doc, rows);
    errs.extend(check_layout(doc, rows, spec));
    errs.extend(check_size(doc, rows, spec));
    errs.extend(check_must_not(doc));
    errs.extend(check_depends_on(doc, rows));
    errs.extend(check_environment(doc));
    errs.extend(check_table(doc, rows));
    errs
}

/// The body of the `## <heading>` section, up to the next `## ` line.
fn heading_body(doc: &str, heading: &str) -> Option<String> {
    let marker = format!("## {heading}");
    let mut lines = doc.lines().skip_while(|l| l.trim_end() != marker);
    lines.next()?;
    let body: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
    Some(body.join("\n"))
}

fn section_body(doc: &str, id: &str) -> Option<String> {
    sections(doc)
        .into_iter()
        .find(|(sid, _, _)| sid == id)
        .map(|(_, _, body)| body)
}

/// AC-06: every `depends_on` id of a row appears in its `**Depends on**:` part.
fn check_depends_on(doc: &str, rows: &[Row]) -> Vec<String> {
    let mut errs = Vec::new();
    for r in rows {
        let Some(body) = section_body(doc, &r.id) else {
            continue;
        };
        let text = part(&body, "Depends on").unwrap_or("");
        for dep in r.depends_on.iter().filter(|d| !text.contains(d.as_str())) {
            errs.push(format!(
                "row {}: the Depends on part does not name {dep}",
                r.id
            ));
        }
    }
    errs
}

const NO_NEEDS: &str = "none beyond the Dev Container gates";

/// The state (`yes` or `no`) of each environment item, with the failures of its lines.
fn environment_items(doc: &str) -> (BTreeMap<&'static str, String>, Vec<String>) {
    let mut errs = Vec::new();
    let mut states = BTreeMap::new();
    let Some(env) = heading_body(doc, "Environment today") else {
        errs.push("the section `## Environment today` is missing".to_string());
        return (states, errs);
    };
    for item in ENV_ITEMS {
        let prefix = format!("- {item}:");
        let lines: Vec<&str> = env.lines().filter(|l| l.starts_with(&prefix)).collect();
        if lines.len() != 1 {
            errs.push(format!(
                "environment item `{item}` has {} lines, not exactly one",
                lines.len()
            ));
            continue;
        }
        let rest = lines[0][prefix.len()..].trim();
        let state = rest.split('.').next().unwrap_or("");
        let source = rest.split_once("Source:").map_or("", |(_, s)| s.trim());
        if (state != "yes" && state != "no") || !rest.starts_with(&format!("{state}. Source:")) {
            errs.push(format!(
                "environment item `{item}`: the line is not `yes|no. Source: <source>`"
            ));
        } else if source.is_empty() {
            errs.push(format!("environment item `{item}` has no Source"));
        } else {
            states.insert(item, state.to_string());
        }
    }
    (states, errs)
}

/// AC-07: eight item lines, and each row's needs name items that say `no`.
fn check_environment(doc: &str) -> Vec<String> {
    let (states, mut errs) = environment_items(doc);
    for (id, _, body) in sections(doc) {
        let needs = part(&body, "Environment needs").unwrap_or("");
        if needs == NO_NEEDS {
            continue;
        }
        for name in needs.split("; ") {
            match states.get(name) {
                Some(s) if s == "no" => {}
                _ => errs.push(format!(
                    "row {id}: environment need `{name}` is not one of the eight items that say no"
                )),
            }
        }
    }
    errs
}

/// The lines of the summary table: `(order, row, feature, verdict)`; the order is raw text.
fn table_lines(doc: &str) -> Vec<(String, String, String, String)> {
    let body = heading_body(doc, "Summary").unwrap_or_default();
    body.lines()
        .filter(|l| l.starts_with('|'))
        .map(|l| {
            let c: Vec<String> = l
                .trim_matches('|')
                .split('|')
                .map(|x| x.trim().to_string())
                .collect();
            c
        })
        .filter(|c| c.len() == 4 && c[0] != "Order" && !c[0].starts_with('-'))
        .map(|c| (c[0].clone(), c[1].clone(), c[2].clone(), c[3].clone()))
        .collect()
}

fn section_verdict(doc: &str, id: &str) -> Option<String> {
    section_body(doc, id).and_then(|b| layout(&b).verdict)
}

/// AC-09: the summary table has one line per row, the section verdicts, orders 1..=n and a
/// dependency order; a row with a blocked dependency is blocked and its Needs names it.
fn check_table(doc: &str, rows: &[Row]) -> Vec<String> {
    let mut errs = Vec::new();
    let lines = table_lines(doc);
    let mut orders: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows {
        let mine: Vec<_> = lines.iter().filter(|l| l.1 == r.id).collect();
        if mine.len() != 1 {
            errs.push(format!(
                "row {}: the summary table has {} lines for it, not one",
                r.id,
                mine.len()
            ));
            continue;
        }
        let (order, _, _, verdict) = mine[0];
        if let Ok(n) = order.parse::<usize>() {
            orders.insert(r.id.as_str(), n);
        }
        if section_verdict(doc, &r.id).as_deref() != Some(verdict.as_str()) {
            errs.push(format!(
                "row {}: the table verdict `{verdict}` differs from the section verdict",
                r.id
            ));
        }
    }
    for n in 1..=rows.len() {
        let count = lines.iter().filter(|l| l.0 == n.to_string()).count();
        if count != 1 {
            errs.push(format!("order {n} is used {count} times, not once"));
        }
    }
    for (_, id, _, _) in lines.iter().filter(|l| {
        l.0.parse::<usize>()
            .map_or(true, |n| n == 0 || n > rows.len())
    }) {
        errs.push(format!(
            "row {id}: the order is not a number from 1 to {}",
            rows.len()
        ));
    }
    errs.extend(check_table_dependencies(doc, rows, &orders));
    errs
}

fn check_table_dependencies(
    doc: &str,
    rows: &[Row],
    orders: &BTreeMap<&str, usize>,
) -> Vec<String> {
    let mut errs = Vec::new();
    for r in rows {
        for dep in r
            .depends_on
            .iter()
            .filter(|d| rows.iter().any(|x| &x.id == *d))
        {
            let pair = (orders.get(r.id.as_str()), orders.get(dep.as_str()));
            if let (Some(a), Some(b)) = pair
                && b >= a
            {
                errs.push(format!(
                    "row {} (order {a}) must come after its dependency {dep} (order {b})",
                    r.id
                ));
            }
            if section_verdict(doc, dep).as_deref() != Some("blocked") {
                continue;
            }
            let own = section_body(doc, &r.id).unwrap_or_default();
            if section_verdict(doc, &r.id).as_deref() != Some("blocked") {
                errs.push(format!(
                    "row {} depends on blocked row {dep} and is not blocked",
                    r.id
                ));
            } else if !part(&own, "Needs").unwrap_or("").contains(dep.as_str()) {
                errs.push(format!("row {}: the Needs line does not name {dep}", r.id));
            }
        }
    }
    errs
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

/// Replace `from` by `to` inside the section of row `id` only.
fn edit(doc: &str, id: &str, from: &str, to: &str) -> String {
    let start = doc.find(&format!("## {id} ")).unwrap();
    let end = doc[start + 3..]
        .find("\n## ")
        .map_or(doc.len(), |e| start + 3 + e + 1);
    let slice = &doc[start..end];
    assert!(slice.contains(from), "{from:?} not in section {id}");
    format!(
        "{}{}{}",
        &doc[..start],
        slice.replacen(from, to, 1),
        &doc[end..]
    )
}

const BLOCK: &str = "```\ntext\n```\n";

fn errors_after(id: &str, from: &str, to: &str) -> Vec<String> {
    let (rows, spec) = synthetic();
    let doc = edit(&valid_doc(&rows, &spec), id, from, to);
    check_review(&doc, &rows, &spec)
}

/// Like `errors_after`, but only the layout check: the edit changes a verdict in the section
/// and not in the summary table, which `check_table` would report.
fn layout_errors_after(id: &str, from: &str, to: &str) -> Vec<String> {
    let (rows, spec) = synthetic();
    let doc = edit(&valid_doc(&rows, &spec), id, from, to);
    check_layout(&doc, &rows, &spec)
}

/// A one-row world whose criterion has `n` list items.
fn one_row(n: usize) -> (Vec<Row>, String) {
    let rows = vec![row("002", "alpha", &["001"], &["AC-01"])];
    let mut spec = String::from("# Spec\n\n- **AC-01** x\n");
    for i in 0..n {
        spec.push_str(&format!("  - item {i}\n"));
    }
    (rows, spec)
}

#[test]
fn ac03_ready_then_block_fails() {
    let errs = errors_after(
        "002",
        "**Verdict**: ready\n",
        &format!("**Verdict**: ready\n\n{BLOCK}"),
    );
    assert!(has_msg(&errs, &["row 002"]), "{errs:?}");
}

#[test]
fn ac03_change_without_block_fails() {
    let errs = errors_after(
        "002",
        "**Verdict**: ready\n",
        "**Verdict**: change before running\n",
    );
    assert!(has_msg(&errs, &["row 002", "no fenced block"]), "{errs:?}");
}

#[test]
fn ac03_change_with_block_passes() {
    let to = format!("**Verdict**: change before running\n\n{BLOCK}");
    assert_eq!(
        layout_errors_after("002", "**Verdict**: ready\n", &to),
        Vec::<String>::new()
    );
}

#[test]
fn ac03_blocked_with_needs_passes() {
    let to = "**Verdict**: blocked\n\n**Needs**: D-21 decided (LLM provider and account)\n";
    assert_eq!(
        layout_errors_after("002", "**Verdict**: ready\n", to),
        Vec::<String>::new()
    );
}

#[test]
fn ac03_blocked_not_fit_two_blocks_passes() {
    let to = "**Verdict**: blocked\n\n**Needs**: D-21 decided\n\n```\none\n```\n\n```\ntwo\n```\n";
    let from = "**Verdict**: change before running\n\n```\npart one\n```\n\n```\npart two\n```\n";
    assert_eq!(layout_errors_after("011", from, to), Vec::<String>::new());
}

#[test]
fn ac03_blocked_not_fit_no_block_fails() {
    let to = "**Verdict**: blocked\n\n**Needs**: D-21 decided\n";
    let from = "**Verdict**: change before running\n\n```\npart one\n```\n\n```\npart two\n```\n";
    let errs = errors_after("011", from, to);
    assert!(has_msg(&errs, &["row 011", "no fenced block"]), "{errs:?}");
}

#[test]
fn ac03_blocked_without_needs_fails() {
    let errs = errors_after("002", "**Verdict**: ready\n", "**Verdict**: blocked\n");
    assert!(has_msg(&errs, &["row 002", "Needs"]), "{errs:?}");
}

#[test]
fn ac03_bad_verdict_value_fails() {
    for bad in ["Ready", "ready with changes"] {
        let errs = errors_after(
            "002",
            "**Verdict**: ready\n",
            &format!("**Verdict**: {bad}\n"),
        );
        assert!(has_msg(&errs, &["row 002", bad]), "{bad}: {errs:?}");
    }
}

#[test]
fn ac03_part_after_verdict_fails() {
    let to = "**Verdict**: ready\n\n**Environment needs**: none\n";
    let errs = errors_after("002", "**Verdict**: ready\n", to);
    assert!(has_msg(&errs, &["row 002"]), "{errs:?}");
}

#[test]
fn ac04_wrong_count_names_both() {
    let errs = errors_after("002", "**Size**: 1, fits.", "**Size**: 9, fits.");
    assert!(
        has_msg(&errs, &["row 002", "written 9", "computed 1"]),
        "{errs:?}"
    );
}

#[test]
fn ac04_21_fits_fails() {
    let errs = errors_after("011", "13, does not fit.", "13, fits.");
    assert!(has_msg(&errs, &["row 011", "more than 12"]), "{errs:?}");
}

#[test]
fn ac04_12_fits_passes() {
    let (rows, spec) = one_row(12);
    let doc = valid_doc(&rows, &spec);
    assert!(doc.contains("**Size**: 12, fits."));
    assert_eq!(check_review(&doc, &rows, &spec), Vec::<String>::new());
}

#[test]
fn ac04_13_needs_not_ready() {
    let (rows, spec) = one_row(13);
    let doc = valid_doc(&rows, &spec);
    assert!(doc.contains("**Size**: 13, does not fit."));
    assert_eq!(check_review(&doc, &rows, &spec), Vec::<String>::new());
    let ready = edit(
        &doc,
        "002",
        &doc[doc.find("**Verdict**").unwrap()..],
        "**Verdict**: ready\n",
    );
    let errs = check_review(&ready, &rows, &spec);
    assert!(has_msg(&errs, &["row 002", "not ready"]), "{errs:?}");
    let one_block = edit(&doc, "002", "```\npart two\n```\n", "");
    let errs = check_review(&one_block, &rows, &spec);
    assert!(
        has_msg(&errs, &["row 002", "two fenced blocks"]),
        "{errs:?}"
    );
}

#[test]
fn ac05_section_without_must_not_line_fails() {
    let errs = errors_after("002", "- Must not change other files.", "- Nothing.");
    assert!(has_msg(&errs, &["row 002", "Must not"]), "{errs:?}");
}

// ---- AC-06, AC-07, AC-09 ----

fn synthetic_errors(f: impl Fn(&str) -> String) -> Vec<String> {
    let (rows, spec) = synthetic();
    check_review(&f(&valid_doc(&rows, &spec)), &rows, &spec)
}

/// Make section `id` blocked (keeping any fenced blocks), in the section and in the table.
fn block_row(doc: &str, id: &str, was: &str, needs: &str) -> String {
    let doc = edit(
        doc,
        id,
        &format!("**Verdict**: {was}\n"),
        &format!("**Verdict**: blocked\n\n**Needs**: {needs}\n"),
    );
    let from = format!("| {id} |");
    let start = doc.find(&from).unwrap();
    let end = start + doc[start..].find('\n').unwrap();
    let line = doc[start..end].replace(was, "blocked");
    format!("{}{line}{}", &doc[..start], &doc[end..])
}

#[test]
fn ac06_missing_depends_on_id_fails() {
    let errs = errors_after("011", "**Depends on**: 002", "**Depends on**: none");
    assert!(has_msg(&errs, &["011", "002"]), "{errs:?}");
}

#[test]
fn ac07_eight_lines_pass() {
    let (rows, spec) = synthetic();
    assert_eq!(
        check_environment(&valid_doc(&rows, &spec)),
        Vec::<String>::new()
    );
}

#[test]
fn ac07_missing_wasm_runtime_fails() {
    let errs = synthetic_errors(|d| d.replace("- wasm runtime: no. Source: test\n", ""));
    assert!(has_msg(&errs, &["wasm runtime"]), "{errs:?}");
}

#[test]
fn ac07_missing_source_fails() {
    let errs =
        synthetic_errors(|d| d.replace("- wasm runtime: no. Source: test", "- wasm runtime: no."));
    assert!(has_msg(&errs, &["wasm runtime", "Source"]), "{errs:?}");
}

#[test]
fn ac07_need_with_no_item_passes() {
    let errs = errors_after("002", NO_NEEDS, "Node.js and pnpm; LLVM and clang");
    assert_eq!(errs, Vec::<String>::new());
}

#[test]
fn ac07_need_with_yes_item_fails() {
    let (rows, spec) = synthetic();
    let doc = edit(
        &valid_doc(&rows, &spec),
        "002",
        NO_NEEDS,
        "Node.js and pnpm",
    )
    .replace("- Node.js and pnpm: no.", "- Node.js and pnpm: yes.");
    let errs = check_review(&doc, &rows, &spec);
    assert!(has_msg(&errs, &["002", "Node.js and pnpm"]), "{errs:?}");
}

#[test]
fn ac07_none_passes() {
    let (rows, spec) = synthetic();
    assert!(valid_doc(&rows, &spec).contains(NO_NEEDS));
    assert_eq!(
        check_environment(&valid_doc(&rows, &spec)),
        Vec::<String>::new()
    );
}

#[test]
fn ac07_unknown_need_name_fails() {
    let errs = errors_after("017", NO_NEEDS, "wasmtime");
    assert!(has_msg(&errs, &["017", "wasmtime"]), "{errs:?}");
}

#[test]
fn ac09_valid_table_passes() {
    let (rows, spec) = synthetic();
    assert_eq!(
        check_table(&valid_doc(&rows, &spec), &rows),
        Vec::<String>::new()
    );
    let doc = block_row(
        &valid_doc(&rows, &spec),
        "011",
        "change before running",
        "D-99 decided",
    );
    let doc = block_row(&doc, "017", "ready", "011 merged");
    assert_eq!(check_review(&doc, &rows, &spec), Vec::<String>::new());
}

#[test]
fn ac09_dependency_later_order_fails() {
    let errs = synthetic_errors(|d| {
        d.replace("| 1 | 002 |", "| 9 | 002 |")
            .replace("| 3 | 017 |", "| 1 | 017 |")
            .replace("| 9 | 002 |", "| 3 | 002 |")
    });
    assert!(
        has_msg(&errs, &["011", "002"]) || has_msg(&errs, &["002", "017"]),
        "{errs:?}"
    );
    let errs = synthetic_errors(|d| {
        d.replace("| 2 | 011 |", "| 7 | 011 |")
            .replace("| 3 | 017 |", "| 2 | 017 |")
            .replace("| 7 | 011 |", "| 3 | 011 |")
    });
    assert!(has_msg(&errs, &["017", "011"]), "{errs:?}");
}

#[test]
fn ac09_verdict_differs_fails() {
    let errs =
        synthetic_errors(|d| d.replace("| 017 | gamma | ready |", "| 017 | gamma | blocked |"));
    assert!(has_msg(&errs, &["017", "differs"]), "{errs:?}");
}

#[test]
fn ac09_repeated_order_fails() {
    let errs = synthetic_errors(|d| d.replace("| 3 | 017 |", "| 2 | 017 |"));
    assert!(has_msg(&errs, &["order 2"]), "{errs:?}");
}

#[test]
fn ac09_missing_row_fails() {
    let errs = synthetic_errors(|d| d.replace("| 3 | 017 | gamma | ready |\n", ""));
    assert!(has_msg(&errs, &["017", "summary table"]), "{errs:?}");
}

#[test]
fn ac09_blocked_dependency_ready_row_fails() {
    let (rows, spec) = synthetic();
    let doc = block_row(
        &valid_doc(&rows, &spec),
        "011",
        "change before running",
        "D-99 decided",
    );
    let errs = check_review(&doc, &rows, &spec);
    assert!(has_msg(&errs, &["017", "011", "not blocked"]), "{errs:?}");
}

#[test]
fn ac09_needs_without_dependency_id_fails() {
    let (rows, spec) = synthetic();
    let doc = block_row(
        &valid_doc(&rows, &spec),
        "011",
        "change before running",
        "D-99 decided",
    );
    let doc = block_row(&doc, "017", "ready", "D-98 decided");
    let errs = check_review(&doc, &rows, &spec);
    assert!(has_msg(&errs, &["017", "Needs", "011"]), "{errs:?}");
}

/// Reads the real review document and the real spec; a missing document fails naming the path.
fn real_inputs() -> (String, Vec<Row>, String) {
    let root = common::workspace_root();
    let doc = std::fs::read_to_string(root.join("docs/work-item-review.md"))
        .unwrap_or_else(|e| panic!("cannot read docs/work-item-review.md: {e}"));
    let spec = std::fs::read_to_string(root.join(".factory9/system-spec.md")).unwrap();
    (doc, load_rows(&root), spec)
}

fn assert_no_failure(errs: Vec<String>) {
    for e in &errs {
        println!("{e}");
    }
    assert!(errs.is_empty(), "{} failures: {errs:?}", errs.len());
}

#[test]
fn ac01_real_document_has_one_section_per_row() {
    let (doc, rows, _) = real_inputs();
    assert_no_failure(check_sections(&doc, &rows));
}

#[test]
fn ac03_ac04_ac05_real_document_layout() {
    let (doc, rows, spec) = real_inputs();
    let mut errs = check_layout(&doc, &rows, &spec);
    errs.extend(check_size(&doc, &rows, &spec));
    errs.extend(check_must_not(&doc));
    assert_no_failure(errs);
}

#[test]
fn ac06_ac07_ac09_real_document_table_and_environment() {
    let (doc, rows, _) = real_inputs();
    let mut errs = check_depends_on(&doc, &rows);
    errs.extend(check_environment(&doc));
    errs.extend(check_table(&doc, &rows));
    assert_no_failure(errs);
}
