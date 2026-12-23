//! Tests for the envelope types and `docs/diagnostics.md` (AC-10, AC-11).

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
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/diagnostics.md"
    ))
    .unwrap();
    for code in DiagnosticCode::ALL {
        let name = to_json(code);
        let name = name.as_str().unwrap();
        assert!(
            doc.contains(name),
            "{name} missing from docs/diagnostics.md"
        );
    }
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
