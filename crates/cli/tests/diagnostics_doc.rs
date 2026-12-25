//! Tests for the envelope types and `docs/diagnostics.md` (AC-10, AC-11).

mod common;

use model::diagnostic::{Diagnostic, DiagnosticCode, Severity};
use model::output::Envelope;
use model::status::Status;
use model::versions::VersionInfo;
use serde_json::{Value, json};

fn to_json<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap()
}

#[test]
fn ac10_every_code_is_in_the_doc() {
    let doc =
        std::fs::read_to_string(common::workspace_root().join("docs/diagnostics.md")).unwrap();
    for code in DiagnosticCode::ALL {
        let name = to_json(code);
        let name = name.as_str().unwrap();
        assert!(
            doc.contains(name),
            "{name} missing from docs/diagnostics.md"
        );
    }
}

fn doc_row(doc: &str, code: &str) -> String {
    let key = format!("| `{code}` |");
    doc.lines()
        .find(|l| l.starts_with(&key))
        .unwrap_or_else(|| panic!("{code} row missing"))
        .to_string()
}

#[test]
fn ac09_new_codes_have_status_and_exit_in_the_doc() {
    let doc =
        std::fs::read_to_string(common::workspace_root().join("docs/diagnostics.md")).unwrap();
    for (code, status, exit) in [
        ("SCHEMA_INVALID", "FAIL", "1"),
        ("VERSION_UNSUPPORTED", "ERROR", "3"),
        ("LIMIT_EXCEEDED", "ERROR", "3"),
    ] {
        let row = doc_row(&doc, code);
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 4, "{row}");
        assert_eq!(cells[2], format!("`{status}`"), "{row}");
        assert_eq!(cells[3], exit, "{row}");
    }
}

#[test]
fn ac09_usage_error_row_is_unchanged() {
    let doc =
        std::fs::read_to_string(common::workspace_root().join("docs/diagnostics.md")).unwrap();
    assert_eq!(
        doc_row(&doc, "USAGE_ERROR"),
        "| `USAGE_ERROR` | The flags or arguments of the command are wrong (no subcommand, an unknown subcommand or flag, `-v` together with `-q`). | `ERROR` | 2 |"
    );
}

#[test]
fn ac10_status_json_names() {
    let cases = [
        (Status::Pass, "PASS"),
        (Status::Fail, "FAIL"),
        (Status::Unknown, "UNKNOWN"),
        (Status::NotRun, "NOT_RUN"),
        (Status::Error, "ERROR"),
        (Status::NotApplicable, "NOT_APPLICABLE"),
    ];
    for (s, name) in cases {
        assert_eq!(to_json(&s), json!(name));
    }
}

#[test]
fn ac10_severity_and_usage_diagnostic_json() {
    assert_eq!(to_json(&Severity::Error), json!("error"));
    assert_eq!(to_json(&Severity::Warning), json!("warning"));
    assert_eq!(
        to_json(&Diagnostic::usage("unknown flag --x")),
        json!({
            "code": "USAGE_ERROR",
            "severity": "error",
            "message": "unknown flag --x",
            "elementId": null,
            "location": null,
            "graphVersion": null,
            "jsonPointer": null
        })
    );
}

#[test]
fn ac11_version_info_json() {
    assert_eq!(
        to_json(&VersionInfo::current()),
        json!({
            "cliVersion": "0.1.0",
            "graphSchemaVersion": "0.1",
            "semanticsVersion": "0.1",
            "abiVersion": "0.1"
        })
    );
}

#[test]
fn ac10_envelope_without_result_has_all_six_keys() {
    let e = Envelope::<()>::new(None, Status::Error);
    let v = to_json(&e);
    assert_eq!(
        v,
        json!({
            "schemaVersion": "0.1",
            "command": null,
            "status": "ERROR",
            "diagnostics": [],
            "artifacts": [],
            "result": null
        })
    );
    assert_eq!(v.as_object().unwrap().len(), 6);
}
