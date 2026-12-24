//! AC-08, AC-10: usage errors.

mod common;

use common::{assert_one_object, run_alg};

/// AC-10: the call, and the text the message must contain.
const ROWS: &[(&[&str], &str)] = &[
    (&[], "a subcommand is required"),
    (&["validate"], "validate"),
    (&["validate", "x.json"], "validate"),
    (&["--bogus"], "--bogus"),
    (&["-v", "-q", "--version"], "cannot be used together"),
    (&["-h", "--bogus"], "--bogus"),
];

#[test]
fn ac10_usage_errors() {
    for (args, text) in ROWS {
        let out = run_alg(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let v = assert_one_object(&out.stdout); // AC-08
        assert!(v["command"].is_null(), "{args:?}");
        assert_eq!(v["status"], "ERROR", "{args:?}");
        let d = v["diagnostics"].as_array().unwrap();
        assert_eq!(d.len(), 1, "{args:?}");
        assert_eq!(d[0]["code"], "USAGE_ERROR");
        assert_eq!(d[0]["severity"], "error");
        let m = d[0]["message"].as_str().unwrap();
        assert!(m.contains(text), "{args:?}: {m}");
        for k in ["elementId", "location", "graphVersion", "jsonPointer"] {
            assert!(d[0][k].is_null(), "{args:?}: {k}");
        }
        assert_eq!(v["artifacts"], serde_json::json!([]));
        assert!(v["result"].is_null());
    }
}

#[test]
fn ac10_v_q_names_an_option() {
    let out = run_alg(&["-v", "-q", "--version"]);
    let v = assert_one_object(&out.stdout);
    let m = v["diagnostics"][0]["message"].as_str().unwrap();
    assert!(m.contains("-q") || m.contains("-v"), "{m}");
}
