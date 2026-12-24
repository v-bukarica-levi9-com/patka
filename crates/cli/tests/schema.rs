//! Envelope schema examples (AC-09).

mod common;

use serde_json::{Value, json};

const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn valid() -> Value {
    json!({"schemaVersion":"0.1","command":"version","status":"PASS",
           "diagnostics":[],"artifacts":[],"result":{}})
}

fn with(mut v: Value, key: &str, value: Value) -> Value {
    v[key] = value;
    v
}

fn accepts(v: &Value) -> bool {
    common::envelope_schema().is_valid(v)
}

#[test]
fn ac09_valid_envelope_is_accepted() {
    assert!(accepts(&valid()));
}

#[test]
fn ac09_usage_error_envelope_is_accepted() {
    let v = json!({"schemaVersion":"0.1","command":null,"status":"ERROR",
        "diagnostics":[{"code":"USAGE_ERROR","severity":"error","message":"m",
        "elementId":null,"location":null,"graphVersion":null,"jsonPointer":null}],
        "artifacts":[],"result":null});
    assert!(accepts(&v));
}

#[test]
fn ac09_missing_diagnostics_is_rejected() {
    let mut v = valid();
    v.as_object_mut().unwrap().remove("diagnostics");
    assert!(!accepts(&v));
}

#[test]
fn ac09_extra_field_is_rejected() {
    assert!(!accepts(&with(valid(), "extra", json!(1))));
}

#[test]
fn ac09_not_applicable_status_is_rejected() {
    assert!(!accepts(&with(valid(), "status", json!("NOT_APPLICABLE"))));
}

#[test]
fn ac09_lowercase_status_is_rejected() {
    assert!(!accepts(&with(valid(), "status", json!("pass"))));
}

#[test]
fn ac09_bad_sha256_is_rejected() {
    let a = json!([{"kind":"svg","path":"a.svg","sha256":"ABC"}]);
    assert!(!accepts(&with(valid(), "artifacts", a)));
}

#[test]
fn ac09_good_sha256_is_accepted() {
    let a = json!([{"kind":"svg","path":"a.svg","sha256":SHA}]);
    assert!(accepts(&with(valid(), "artifacts", a)));
}

#[test]
fn ac09_other_schema_version_is_rejected() {
    assert!(!accepts(&with(valid(), "schemaVersion", json!("0.2"))));
}

#[test]
fn ac09_version_result_schema_loads() {
    let ok = json!({"cliVersion":"0.1.0","graphSchemaVersion":"0.1",
                    "semanticsVersion":"0.1","abiVersion":"0.1"});
    assert!(common::version_result_schema().is_valid(&ok));
}
