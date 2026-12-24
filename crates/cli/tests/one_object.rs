//! AC-08, THR-04: the shared helper `common::assert_one_object` on literal byte strings.

mod common;

use std::panic::catch_unwind;

const VALID: &str = r#"{"schemaVersion":"0.1","command":"version","status":"PASS","diagnostics":[],"artifacts":[],"result":{}}"#;

fn accepts(stdout: &[u8]) -> bool {
    catch_unwind(|| {
        common::assert_one_object(stdout);
    })
    .is_ok()
}

fn with(prefix: &str, suffix: &str) -> Vec<u8> {
    format!("{prefix}{VALID}{suffix}").into_bytes()
}

#[test]
fn ac08_valid_envelope_with_newline_passes() {
    assert!(accepts(&with("", "\n")));
}

#[test]
fn ac08_leading_space_fails() {
    assert!(!accepts(&with(" ", "\n")));
}

#[test]
fn ac08_leading_newline_fails() {
    assert!(!accepts(&with("\n", "\n")));
}

#[test]
fn ac08_no_newline_fails() {
    assert!(!accepts(&with("", "")));
}

#[test]
fn ac08_crlf_fails() {
    assert!(!accepts(&with("", "\r\n")));
}

#[test]
fn ac08_two_newlines_fail() {
    assert!(!accepts(&with("", "\n\n")));
}

#[test]
fn ac08_two_objects_fail() {
    assert!(!accepts(&with("", &format!("\n{VALID}\n"))));
}

#[test]
fn ac08_log_line_before_object_fails() {
    assert!(!accepts(&with("INFO started\n", "\n")));
}
