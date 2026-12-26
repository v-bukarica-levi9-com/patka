//! The input check for untrusted input: size, parse and `schemaVersion` (system spec 5.3 and 10.1).
//!
//! Order: byte size, JSON parse, `schemaVersion`, schema, then counts (`check_graph`).
//! Nothing here panics on input and nothing logs.

mod counts;
mod schema;
pub use counts::check_counts;

use crate::config::Limits;
use crate::diagnostic::{Diagnostic, DiagnosticCode, Severity};
use crate::graph::Graph;
use crate::status::Status;
use crate::versions::GRAPH_SCHEMA_VERSION;

/// The longest diagnostic message, in characters.
const MAX_MESSAGE_CHARS: usize = 200;
/// The longest echoed version text, in characters, before the ellipsis.
const MAX_FOUND_CHARS: usize = 32;

/// The kind of an untrusted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    Graph,
    Contract,
    TestSet,
    Proposal,
    Manifest,
    AgentReply,
}

impl InputKind {
    /// The name used in messages.
    pub fn name(self) -> &'static str {
        match self {
            InputKind::Graph => "graph",
            InputKind::Contract => "contract",
            InputKind::TestSet => "test set",
            InputKind::Proposal => "proposal",
            InputKind::Manifest => "manifest",
            InputKind::AgentReply => "agent reply",
        }
    }
}

/// A rejected input: the command status and the diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub status: Status,
    pub diagnostics: Vec<Diagnostic>,
}

/// Build one error diagnostic; the message is cut to 200 characters. Shared by the input checks.
pub(crate) fn input_diagnostic(
    code: DiagnosticCode,
    pointer: Option<&str>,
    message: String,
) -> Diagnostic {
    let message = match message.char_indices().nth(MAX_MESSAGE_CHARS) {
        Some((i, _)) => message[..i].to_string(),
        None => message,
    };
    Diagnostic {
        code,
        severity: Severity::Error,
        message,
        element_id: None,
        location: None,
        graph_version: None,
        json_pointer: pointer.map(str::to_string),
    }
}

fn reject(status: Status, d: Diagnostic) -> Rejection {
    Rejection {
        status,
        diagnostics: vec![d],
    }
}

/// The byte limit of a kind; the manifest has no size step.
fn size_limit(kind: InputKind, limits: &Limits) -> Option<u64> {
    match kind {
        InputKind::Manifest => None,
        InputKind::TestSet => Some(limits.max_input_bytes_test_set),
        _ => Some(limits.max_input_bytes),
    }
}

/// Step 1: reject input over the byte limit (`LIMIT_EXCEEDED`, `ERROR`). Exactly the limit passes.
pub fn check_size(kind: InputKind, bytes: &[u8], limits: &Limits) -> Result<(), Rejection> {
    let Some(limit) = size_limit(kind, limits) else {
        return Ok(());
    };
    let n = bytes.len() as u64;
    if n > limit {
        let message = format!(
            "max_input_bytes: the {} has {} bytes, over the limit of {}",
            kind.name(),
            n,
            limit
        );
        return Err(reject(
            Status::Error,
            input_diagnostic(DiagnosticCode::LimitExceeded, None, message),
        ));
    }
    Ok(())
}

/// Size, parse, then `schemaVersion`. Returns the parsed document.
///
/// Deviation D-1: for `AgentReply` the version step is skipped here; row 014 adds it with the reply schema.
pub fn check_document(
    kind: InputKind,
    bytes: &[u8],
    limits: &Limits,
) -> Result<serde_json::Value, Rejection> {
    check_size(kind, bytes, limits)?;
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| {
        reject(
            Status::Fail,
            input_diagnostic(
                DiagnosticCode::SchemaInvalid,
                Some(""),
                format!("not valid JSON: {e}"),
            ),
        )
    })?;
    if kind != InputKind::AgentReply {
        check_version(kind, &value)?;
    }
    Ok(value)
}

/// The whole check of an untrusted graph: size, parse, version, schema, counts.
pub fn check_graph(bytes: &[u8], limits: &Limits) -> Result<Graph, Rejection> {
    let doc = check_document(InputKind::Graph, bytes, limits)?;
    let graph = schema::check_schema(doc)?;
    check_counts(&graph, limits)?;
    Ok(graph)
}

fn check_version(kind: InputKind, doc: &serde_json::Value) -> Result<(), Rejection> {
    let supported = GRAPH_SCHEMA_VERSION;
    let message = match doc.get("schemaVersion") {
        None => format!(
            "{} schemaVersion is missing; supported: \"{supported}\"",
            kind.name()
        ),
        Some(v) if v.as_str() == Some(supported) => return Ok(()),
        Some(v) => format!(
            "{} schemaVersion {} is not supported; supported: \"{supported}\"",
            kind.name(),
            found_text(v)
        ),
    };
    Err(reject(
        Status::Error,
        input_diagnostic(
            DiagnosticCode::VersionUnsupported,
            Some("/schemaVersion"),
            message,
        ),
    ))
}

/// The JSON text of a value, cut to 32 characters plus an ellipsis.
fn found_text(v: &serde_json::Value) -> String {
    let text = v.to_string();
    match text.char_indices().nth(MAX_FOUND_CHARS) {
        Some((i, _)) => format!("{}\u{2026}", &text[..i]),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_is_cut_on_a_char_boundary() {
        let d = input_diagnostic(DiagnosticCode::SchemaInvalid, None, "é".repeat(300));
        assert_eq!(d.message.chars().count(), 200);
    }
}
