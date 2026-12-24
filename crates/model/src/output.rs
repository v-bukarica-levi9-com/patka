//! The CLI output envelope (system spec 5.3).

use crate::diagnostic::Diagnostic;
use crate::status::Status;
use serde::{Deserialize, Serialize};

/// The version of the envelope.
pub const SCHEMA_VERSION: &str = "0.1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub kind: String,
    pub path: String,
    pub sha256: String,
}

/// The one JSON object a command writes. `command` and `result` serialise as null when `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope<T> {
    pub schema_version: String,
    pub command: Option<String>,
    pub status: Status,
    pub diagnostics: Vec<Diagnostic>,
    pub artifacts: Vec<Artifact>,
    pub result: Option<T>,
}

impl<T> Envelope<T> {
    /// An envelope with the current schema version, no diagnostics, no artifacts and no result.
    pub fn new(command: Option<String>, status: Status) -> Self {
        Envelope {
            schema_version: SCHEMA_VERSION.to_string(),
            command,
            status,
            diagnostics: Vec::new(),
            artifacts: Vec::new(),
            result: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_sets_version_and_empty_parts() {
        let e = Envelope::<()>::new(Some("version".into()), Status::Pass);
        assert_eq!(e.schema_version, "0.1");
        assert_eq!(e.command.as_deref(), Some("version"));
        assert_eq!(e.status, Status::Pass);
        assert!(e.diagnostics.is_empty() && e.artifacts.is_empty() && e.result.is_none());
    }
}
