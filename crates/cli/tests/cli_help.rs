//! AC-08, AC-15: the help call prints usage text, the only output that is not a JSON object.

mod common;

use common::{assert_one_object, run_alg};

/// AC-15: calls that print the help.
const HELP: &[&[&str]] = &[
    &["-h"],
    &["--help"],
    &["-v", "-h"],
    &["-vv", "--help"],
    &["-q", "-h"],
    &["--version", "-h"],
    &["-h", "-h"],
    &["-h", "--help"],
];

/// AC-15: calls with -h and a wrong argument stay usage errors.
const BAD: &[&[&str]] = &[
    &["-h", "--bogus"],
    &["-h", "validate"],
    &["-h", "-v", "-q"],
    &["--help", "validate"],
    &["-v", "-q", "--help"],
];

#[test]
fn ac15_help_prints_usage_text() {
    for args in HELP {
        let out = run_alg(args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        for w in ["alg", "-v", "-q", "--version"] {
            assert!(text.contains(w), "{args:?}: {w}");
        }
        assert!(
            serde_json::from_str::<serde_json::Value>(&text).is_err(),
            "{args:?}: help must not be JSON"
        );
    }
}

#[test]
fn ac15_help_with_a_bad_argument_is_a_usage_error() {
    for args in BAD {
        let out = run_alg(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let v = assert_one_object(&out.stdout); // AC-08
        assert_eq!(v["diagnostics"][0]["code"], "USAGE_ERROR", "{args:?}");
    }
}

#[test]
fn ac08_help_then_bogus_is_one_object() {
    let out = run_alg(&["-h", "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    assert_one_object(&out.stdout);
}
