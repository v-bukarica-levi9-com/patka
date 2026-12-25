//! AC-05, AC-06, AC-07: the size, parse and schemaVersion steps of the input check.

use model::config::Limits;
use model::diagnostic::{DiagnosticCode, Severity};
use model::input::{InputKind, Rejection, check_document, check_size};
use model::status::Status;

const ALL: [InputKind; 6] = [
    InputKind::Graph,
    InputKind::Contract,
    InputKind::TestSet,
    InputKind::Proposal,
    InputKind::Manifest,
    InputKind::AgentReply,
];
const VERSIONED: [InputKind; 5] = [
    InputKind::Graph,
    InputKind::Contract,
    InputKind::TestSet,
    InputKind::Proposal,
    InputKind::Manifest,
];

fn small() -> Limits {
    Limits {
        max_input_bytes: 100,
        max_input_bytes_test_set: 100,
        ..Limits::default()
    }
}

fn one(r: Rejection) -> (Status, DiagnosticCode, Option<String>, String) {
    assert_eq!(r.diagnostics.len(), 1);
    let d = &r.diagnostics[0];
    assert_eq!(d.severity, Severity::Error);
    (r.status, d.code, d.json_pointer.clone(), d.message.clone())
}

fn reject(kind: InputKind, bytes: &[u8], l: &Limits) -> Rejection {
    check_document(kind, bytes, l).unwrap_err()
}

#[test]
fn ac06_over_limit_each_kind() {
    let l = small();
    let big = vec![b'x'; 101];
    for kind in [
        InputKind::Graph,
        InputKind::Contract,
        InputKind::TestSet,
        InputKind::Proposal,
        InputKind::AgentReply,
    ] {
        // Non-JSON too: the size step comes first.
        let (s, c, p, m) = one(reject(kind, &big, &l));
        assert_eq!(s, Status::Error);
        assert_eq!(c, DiagnosticCode::LimitExceeded);
        assert_eq!(p, None);
        assert_eq!(
            m,
            format!(
                "max_input_bytes: the {} has 101 bytes, over the limit of 100",
                kind.name()
            )
        );
    }
}

#[test]
fn ac06_test_set_uses_its_own_limit() {
    let l = Limits {
        max_input_bytes: 10,
        max_input_bytes_test_set: 100,
        ..Limits::default()
    };
    let doc = format!("{{\"schemaVersion\":\"0.1\",\"p\":\"{}\"}}", "a".repeat(30));
    assert!(check_document(InputKind::TestSet, doc.as_bytes(), &l).is_ok());
    assert!(check_size(InputKind::Graph, doc.as_bytes(), &l).is_err());
}

#[test]
fn ac06_manifest_has_no_size_step() {
    let l = small();
    let doc = format!(
        "{{\"schemaVersion\":\"0.1\",\"p\":\"{}\"}}",
        "a".repeat(500)
    );
    assert!(check_document(InputKind::Manifest, doc.as_bytes(), &l).is_ok());
}

#[test]
fn ac06_exactly_the_limit_passes() {
    let l = small();
    let mut doc = b"{\"schemaVersion\":\"0.1\",\"p\":\"".to_vec();
    doc.resize(98, b'a');
    doc.extend_from_slice(b"\"}");
    assert_eq!(doc.len(), 100);
    for kind in ALL {
        assert!(check_document(kind, &doc, &l).is_ok(), "{kind:?}");
    }
    doc.push(b' ');
    assert!(check_size(InputKind::Graph, &doc, &l).is_err());
}

#[test]
fn ac05_missing_version() {
    for kind in VERSIONED {
        for doc in [&b"{}"[..], b"[]", b"3", b"null", b"\"0.1\""] {
            let (s, c, p, m) = one(reject(kind, doc, &Limits::default()));
            assert_eq!(s, Status::Error);
            assert_eq!(c, DiagnosticCode::VersionUnsupported);
            assert_eq!(p.as_deref(), Some("/schemaVersion"));
            assert_eq!(
                m,
                format!(
                    "{} schemaVersion is missing; supported: \"0.1\"",
                    kind.name()
                )
            );
        }
    }
}

#[test]
fn ac05_unsupported_version() {
    for kind in VERSIONED {
        for (doc, found) in [
            (r#"{"schemaVersion":"0.2"}"#, r#""0.2""#),
            (r#"{"schemaVersion":0.1}"#, "0.1"),
            (r#"{"schemaVersion":null}"#, "null"),
            (r#"{"schemaVersion":""}"#, r#""""#),
        ] {
            let (s, c, p, m) = one(reject(kind, doc.as_bytes(), &Limits::default()));
            assert_eq!(s, Status::Error);
            assert_eq!(c, DiagnosticCode::VersionUnsupported);
            assert_eq!(p.as_deref(), Some("/schemaVersion"));
            assert_eq!(
                m,
                format!(
                    "{} schemaVersion {found} is not supported; supported: \"0.1\"",
                    kind.name()
                )
            );
        }
    }
}

#[test]
fn ac05_long_version_is_cut() {
    let doc = format!("{{\"schemaVersion\":\"{}\"}}", "x".repeat(1000));
    let (_, _, _, m) = one(reject(InputKind::Graph, doc.as_bytes(), &Limits::default()));
    assert!(m.chars().count() <= 200);
    let expected_found = format!("\"{}\u{2026}", "x".repeat(31));
    assert!(m.contains(&expected_found), "{m}");
}

#[test]
fn ac05_supported_version_passes_and_returns_the_value() {
    let v = check_document(
        InputKind::Graph,
        br#"{"schemaVersion":"0.1","a":1}"#,
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(v["a"], 1);
}

#[test]
fn ac05_agent_reply_skips_the_version_step() {
    assert!(check_document(InputKind::AgentReply, b"{}", &Limits::default()).is_ok());
}

#[test]
fn ac05_malformed_input_fails_with_schema_invalid() {
    let nested = vec![b'['; 200];
    let cases: Vec<&[u8]> = vec![b"{\"schemaVersion\":\"0.1\",", &[0xFF, 0xFE], &nested, b""];
    for kind in ALL {
        for bytes in &cases {
            let (s, c, p, m) = one(reject(kind, bytes, &Limits::default()));
            assert_eq!(s, Status::Fail);
            assert_eq!(c, DiagnosticCode::SchemaInvalid);
            assert_eq!(p.as_deref(), Some(""));
            assert!(m.starts_with("not valid JSON: "), "{m}");
            assert!(m.chars().count() <= 200);
        }
    }
}

#[test]
fn nfr01_same_input_twice_gives_equal_results() {
    let l = Limits::default();
    for doc in [
        &b"{\"schemaVersion\":\"9\"}"[..],
        b"{",
        b"{\"schemaVersion\":\"0.1\"}",
    ] {
        assert_eq!(
            check_document(InputKind::Graph, doc, &l),
            check_document(InputKind::Graph, doc, &l)
        );
    }
}
