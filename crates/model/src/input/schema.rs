//! Step 3 of the input check: the graph schema (system spec 5.3). The schema file is embedded at
//! build time (NFR-02) and compiled once. All errors are collected, sorted and capped (A-05).

use std::sync::OnceLock;

use jsonschema::Validator;

use super::{Rejection, input_diagnostic, reject};
use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::graph::Graph;
use crate::status::Status;

/// The most `SCHEMA_INVALID` diagnostics reported for one input.
const MAX_DIAGNOSTICS: usize = 100;

const SCHEMA_TEXT: &str = include_str!("../../../../schemas/graph-0.1.schema.json");

fn validator() -> &'static Validator {
    static COMPILED: OnceLock<Validator> = OnceLock::new();
    COMPILED.get_or_init(|| {
        let schema: serde_json::Value =
            serde_json::from_str(SCHEMA_TEXT).expect("the embedded graph schema is JSON");
        jsonschema::draft202012::new(&schema).expect("the embedded graph schema compiles")
    })
}

/// Validate a parsed document against the graph schema and type it.
pub(super) fn check_schema(doc: serde_json::Value) -> Result<Graph, Rejection> {
    let mut found: Vec<(String, String)> = validator()
        .iter_errors(&doc)
        .map(|e| (e.instance_path().to_string(), e.to_string()))
        .collect();
    if !found.is_empty() {
        found.sort();
        found.truncate(MAX_DIAGNOSTICS);
        return Err(Rejection {
            status: Status::Fail,
            diagnostics: found.into_iter().map(|(p, m)| diagnostic(&p, m)).collect(),
        });
    }
    serde_json::from_value::<Graph>(doc).map_err(|e| {
        reject(
            Status::Fail,
            diagnostic("", format!("the graph does not fit its types: {e}")),
        )
    })
}

fn diagnostic(pointer: &str, message: String) -> Diagnostic {
    input_diagnostic(DiagnosticCode::SchemaInvalid, Some(pointer), message)
}
