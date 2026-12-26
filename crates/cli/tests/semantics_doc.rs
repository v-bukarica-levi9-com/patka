//! Tests for `docs/semantics-0.1.md` and `docs/abi-0.1.md` (AC-10, AC-11).

mod common;

use model::graph::OpKind;
use model::versions::{ABI_VERSION, SEMANTICS_VERSION};
use std::collections::BTreeSet;

fn read_doc(name: &str) -> String {
    std::fs::read_to_string(common::workspace_root().join("docs").join(name)).unwrap()
}

fn is_heading(line: &str) -> bool {
    line.starts_with("## ")
}

/// The lines of the section under `## <heading>`, up to the next `## ` heading.
fn section<'a>(doc: &'a str, heading: &str) -> Option<Vec<&'a str>> {
    let want = format!("## {heading}");
    let mut lines = doc.lines().skip_while(|l| l.trim_end() != want);
    lines.next()?;
    Some(lines.take_while(|l| !is_heading(l)).collect())
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

/// The cells of column `column` in the first table under `heading`, without back quotes.
fn table_column(doc: &str, heading: &str, column: &str) -> Result<Vec<String>, String> {
    let lines = section(doc, heading).ok_or(format!("heading `## {heading}` missing"))?;
    let mut rows = lines
        .into_iter()
        .filter(|l| l.trim_start().starts_with('|'));
    let header = cells(
        rows.next()
            .ok_or(format!("no table under `## {heading}`"))?,
    );
    let at = header
        .iter()
        .position(|h| h == column)
        .ok_or(format!("column `{column}` missing under `## {heading}`"))?;
    rows.skip(1) // the separator line
        .map(|r| {
            cells(r)
                .get(at)
                .map(|c| c.trim_matches('`').to_string())
                .ok_or(format!("short row `{r}`"))
        })
        .collect()
}

/// Ok when both lists have the same names; else a message naming the missing and the extra ones.
fn same_names(what: &str, table: &[String], expected: &[String]) -> Result<(), String> {
    let t: BTreeSet<&String> = table.iter().collect();
    let e: BTreeSet<&String> = expected.iter().collect();
    if t.len() != table.len() {
        return Err(format!("{what}: a name is listed twice in {table:?}"));
    }
    let missing: Vec<_> = e.difference(&t).collect();
    let extra: Vec<_> = t.difference(&e).collect();
    if missing.is_empty() && extra.is_empty() {
        Ok(())
    } else {
        Err(format!("{what}: missing {missing:?}, extra {extra:?}"))
    }
}

fn version_line(doc: &str) -> Option<&str> {
    doc.lines()
        .find_map(|l| l.strip_prefix("Version: "))
        .map(str::trim)
}

fn check_headings(doc: &str, headings: &[&str]) -> Result<(), String> {
    let missing: Vec<_> = headings
        .iter()
        .filter(|h| section(doc, h).is_none())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("headings missing: {missing:?}"))
    }
}

fn schema_enum(pointer: &str) -> Vec<String> {
    let path = common::workspace_root().join("schemas/graph-0.1.schema.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    schema
        .pointer(pointer)
        .unwrap_or_else(|| panic!("{pointer} missing in the schema"))
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

const OP_ENUM: &str = "/$defs/operation/properties/op/enum";
const TERM_ENUM: &str = "/$defs/terminator/properties/op/enum";

#[test]
fn ac10_operations_table_equals_schema_enum_and_rust_enum() {
    let doc = read_doc("semantics-0.1.md");
    let table = table_column(&doc, "Operations", "Operation").unwrap();
    same_names("schema operation enum", &table, &schema_enum(OP_ENUM)).unwrap();
    let rust: Vec<String> = OpKind::ALL.iter().map(|k| k.name().to_string()).collect();
    same_names("OpKind::ALL", &table, &rust).unwrap();
}

#[test]
fn ac10_operations_table_has_the_columns() {
    let doc = read_doc("semantics-0.1.md");
    for c in ["Operation", "Operands", "Result", "Rule", "Errors"] {
        table_column(&doc, "Operations", c).unwrap();
    }
}

#[test]
fn ac10_terminators_table_equals_schema_enum() {
    let doc = read_doc("semantics-0.1.md");
    let table = table_column(&doc, "Terminators", "Terminator").unwrap();
    same_names("schema terminator enum", &table, &schema_enum(TERM_ENUM)).unwrap();
    same_names(
        "br, condbr, ret",
        &table,
        &strings(&["br", "condbr", "ret"]),
    )
    .unwrap();
}

#[test]
fn ac10_version_and_headings() {
    let doc = read_doc("semantics-0.1.md");
    assert_eq!(version_line(&doc), Some(SEMANTICS_VERSION));
    check_headings(
        &doc,
        &[
            "Types",
            "Values and constants",
            "Operations",
            "Terminators",
            "Blocks and control flow",
            "Calls",
            "Errors",
            "Limits and timeouts",
        ],
    )
    .unwrap();
}

#[test]
fn ac11_version_and_headings() {
    let doc = read_doc("abi-0.1.md");
    assert_eq!(version_line(&doc), Some(ABI_VERSION));
    check_headings(
        &doc,
        &[
            "Native symbols",
            "Types",
            "Status codes",
            "Windows x86_64",
            "wasm32",
            "Import allowlist",
        ],
    )
    .unwrap();
}

#[test]
fn ac11_status_rows_are_exactly_0_1_2() {
    let doc = read_doc("abi-0.1.md");
    let codes = table_column(&doc, "Status codes", "Code").unwrap();
    let names = table_column(&doc, "Status codes", "Name").unwrap();
    let rows: Vec<(String, String)> = codes.into_iter().zip(names).collect();
    let want: Vec<(String, String)> = [
        ("0", "OK"),
        ("1", "ArithmeticOverflow"),
        ("2", "DivisionByZero"),
    ]
    .iter()
    .map(|(c, n)| (c.to_string(), n.to_string()))
    .collect();
    assert_eq!(rows, want);
}

#[test]
fn ac11_symbol_and_type_text() {
    let doc = read_doc("abi-0.1.md");
    let symbols = section(&doc, "Native symbols").unwrap().join("\n");
    assert!(
        symbols.contains("int32_t f_<id>(<args>, <result>* out)"),
        "{symbols}"
    );
    let types = section(&doc, "Types").unwrap().join("\n");
    assert!(
        types.contains("i64") && types.contains("`int64_t`"),
        "{types}"
    );
    assert!(
        types.contains("bool") && types.contains("`uint8_t`"),
        "{types}"
    );
}

#[test]
fn ac11_allowlist_states_the_rule() {
    let doc = read_doc("abi-0.1.md");
    let text = section(&doc, "Import allowlist").unwrap().join("\n");
    assert!(
        text.contains("no socket, connect or name-resolution function"),
        "{text}"
    );
}

// Unit examples of the comparison.

#[test]
fn ac10_example_table_without_xor_names_xor() {
    let doc = "## Operations\n\n| Operation | Rule |\n|---|---|\n| `and` | x |\n| `or` | y |\n";
    let table = table_column(doc, "Operations", "Operation").unwrap();
    let err = same_names("enum", &table, &strings(&["and", "or", "xor"])).unwrap_err();
    assert!(err.contains("missing [\"xor\"]"), "{err}");
}

#[test]
fn ac10_example_enum_with_shl_names_shl() {
    let table = strings(&["and", "or"]);
    let err = same_names("enum", &table, &strings(&["and", "or", "shl"])).unwrap_err();
    assert!(err.contains("shl"), "{err}");
    let err = same_names("enum", &strings(&["and", "shl"]), &strings(&["and"])).unwrap_err();
    assert!(err.contains("extra [\"shl\"]"), "{err}");
}

#[test]
fn ac10_example_missing_heading_and_column_are_named() {
    let doc = "## Types\n\n| A |\n|---|\n| x |\n";
    assert!(
        table_column(doc, "Operations", "Operation")
            .unwrap_err()
            .contains("Operations")
    );
    assert!(table_column(doc, "Types", "B").unwrap_err().contains("`B`"));
    assert!(
        check_headings(doc, &["Types", "Calls"])
            .unwrap_err()
            .contains("Calls")
    );
}

#[test]
fn ac11_example_wrong_version_line() {
    assert_eq!(version_line("# T\n\nVersion: 0.2\n"), Some("0.2"));
    assert_eq!(version_line("# T\n"), None);
}
