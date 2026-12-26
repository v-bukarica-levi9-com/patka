//! The mapping from the outcome of a command to its exit code (system spec 5.3).

use model::status::Status;

/// The outcome of a command.
// Later rows use the variants that main does not build yet.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
    Unknown,
    NotRun,
    Error(ErrorKind),
}

/// The kind of an `ERROR` outcome.
// Later rows use the variants that main does not build yet.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Usage,
    InputRejected,
    Tool,
    Interrupted,
}

pub fn exit_code(outcome: &Outcome) -> u8 {
    match outcome {
        Outcome::Pass => 0,
        Outcome::Fail | Outcome::Unknown | Outcome::NotRun => 1,
        Outcome::Error(ErrorKind::Usage) => 2,
        Outcome::Error(ErrorKind::InputRejected) => 3,
        Outcome::Error(ErrorKind::Tool) => 4,
        Outcome::Error(ErrorKind::Interrupted) => 130,
    }
}

/// The outcome of an input rejection (`model::input`), by its status: `FAIL` is a finding about the
/// content (exit 1), `ERROR` is input rejected before processing (exit 3). `model::input` gives no other
/// status; one that is not `FAIL` or `ERROR` is a tool fault.
// Later rows call this for the input checks.
#[allow(dead_code)]
pub fn input_outcome(status: Status) -> Outcome {
    match status {
        Status::Fail => Outcome::Fail,
        Status::Error => Outcome::Error(ErrorKind::InputRejected),
        _ => Outcome::Error(ErrorKind::Tool),
    }
}

// Later rows call this for the other commands.
#[allow(dead_code)]
pub fn status(outcome: &Outcome) -> Status {
    match outcome {
        Outcome::Pass => Status::Pass,
        Outcome::Fail => Status::Fail,
        Outcome::Unknown => Status::Unknown,
        Outcome::NotRun => Status::NotRun,
        Outcome::Error(_) => Status::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::config::Limits;
    use model::diagnostic::DiagnosticCode;
    use model::graph::Graph;
    use model::input::{InputKind, check_counts, check_document};

    // AC-13: one test per row of the Examples table.
    #[test]
    fn pass_is_0() {
        assert_eq!(exit_code(&Outcome::Pass), 0);
        assert_eq!(status(&Outcome::Pass), Status::Pass);
    }

    #[test]
    fn fail_is_1() {
        assert_eq!(exit_code(&Outcome::Fail), 1);
        assert_eq!(status(&Outcome::Fail), Status::Fail);
    }

    #[test]
    fn unknown_is_1() {
        assert_eq!(exit_code(&Outcome::Unknown), 1);
        assert_eq!(status(&Outcome::Unknown), Status::Unknown);
    }

    #[test]
    fn not_run_is_1() {
        assert_eq!(exit_code(&Outcome::NotRun), 1);
        assert_eq!(status(&Outcome::NotRun), Status::NotRun);
    }

    #[test]
    fn error_usage_is_2() {
        let o = Outcome::Error(ErrorKind::Usage);
        assert_eq!(exit_code(&o), 2);
        assert_eq!(status(&o), Status::Error);
    }

    #[test]
    fn error_input_rejected_is_3() {
        assert_eq!(exit_code(&Outcome::Error(ErrorKind::InputRejected)), 3);
    }

    #[test]
    fn error_tool_is_4() {
        assert_eq!(exit_code(&Outcome::Error(ErrorKind::Tool)), 4);
    }

    #[test]
    fn error_interrupted_is_130() {
        assert_eq!(exit_code(&Outcome::Error(ErrorKind::Interrupted)), 130);
    }

    fn exit_of(r: model::input::Rejection) -> u8 {
        exit_code(&input_outcome(r.status))
    }

    // AC-05, AC-06: real rejections of model::input give their documented exit.
    #[test]
    fn cut_off_json_is_schema_invalid_exit_1() {
        let r = check_document(
            InputKind::Graph,
            b"{\"schemaVersion\": \"0.1\", \"fun",
            &Limits::default(),
        )
        .unwrap_err();
        assert_eq!(r.diagnostics[0].code, DiagnosticCode::SchemaInvalid);
        assert_eq!(r.status, Status::Fail);
        assert_eq!(exit_of(r), 1);
    }

    #[test]
    fn unsupported_version_is_exit_3() {
        let doc = br#"{"schemaVersion": "0.2", "functions": []}"#;
        let r = check_document(InputKind::Graph, doc, &Limits::default()).unwrap_err();
        assert_eq!(r.diagnostics[0].code, DiagnosticCode::VersionUnsupported);
        assert_eq!(exit_of(r), 3);
    }

    #[test]
    fn oversize_input_is_exit_3() {
        let bytes = vec![b' '; 1_048_577];
        let r = check_document(InputKind::Graph, &bytes, &Limits::default()).unwrap_err();
        assert_eq!(r.diagnostics[0].code, DiagnosticCode::LimitExceeded);
        assert_eq!(exit_of(r), 3);
    }

    #[test]
    fn too_many_functions_is_exit_3() {
        let f = |i: usize| {
            serde_json::json!({"id": format!("f{i}"), "params": [], "result": "i64", "entry": "b0",
                "blocks": [{"id": "b0", "params": [], "ops": [],
                    "term": {"op": "ret", "value": {"i64": "0"}}}]})
        };
        let functions: Vec<_> = (0..257).map(f).collect();
        let doc = serde_json::json!({"schemaVersion": "0.1", "functions": functions});
        let graph: Graph = serde_json::from_value(doc).unwrap();
        let r = check_counts(&graph, &Limits::default()).unwrap_err();
        assert_eq!(r.diagnostics[0].code, DiagnosticCode::LimitExceeded);
        assert_eq!(exit_of(r), 3);
    }

    // AC-05, AC-06: the documented status of each input code.
    #[test]
    fn documented_status_of_each_input_code() {
        let table = [
            (DiagnosticCode::SchemaInvalid, Status::Fail, 1),
            (DiagnosticCode::VersionUnsupported, Status::Error, 3),
            (DiagnosticCode::LimitExceeded, Status::Error, 3),
        ];
        for (code, st, exit) in table {
            assert_eq!(exit_code(&input_outcome(st)), exit, "{code:?}");
        }
    }

    #[test]
    fn other_statuses_are_tool_errors() {
        for st in [Status::Pass, Status::Unknown, Status::NotRun] {
            assert_eq!(input_outcome(st), Outcome::Error(ErrorKind::Tool));
            assert_eq!(exit_code(&input_outcome(st)), 4);
        }
    }
}
