//! Diagnostics (system spec 5.2): a stable code, a severity, a message and optional place fields.

use serde::{Deserialize, Serialize};

/// A stable diagnostic code. The JSON name is upper snake case and is listed in `docs/diagnostics.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticCode {
    UsageError,
    SchemaInvalid,
    VersionUnsupported,
    LimitExceeded,
}

impl DiagnosticCode {
    /// Every code. Later rows add codes here and to the enum.
    pub const ALL: &'static [DiagnosticCode] = &[
        DiagnosticCode::UsageError,
        DiagnosticCode::SchemaInvalid,
        DiagnosticCode::VersionUnsupported,
        DiagnosticCode::LimitExceeded,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// The block a diagnostic points at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub function: String,
    pub block: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub severity: Severity,
    pub message: String,
    pub element_id: Option<String>,
    pub location: Option<Location>,
    pub graph_version: Option<u64>,
    pub json_pointer: Option<String>,
}

impl Diagnostic {
    /// A `USAGE_ERROR` diagnostic with all optional fields `None`.
    pub fn usage(message: impl Into<String>) -> Self {
        Diagnostic {
            code: DiagnosticCode::UsageError,
            severity: Severity::Error,
            message: message.into(),
            element_id: None,
            location: None,
            graph_version: None,
            json_pointer: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_sets_optional_fields_to_none() {
        let d = Diagnostic::usage("bad flag");
        assert_eq!(d.code, DiagnosticCode::UsageError);
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.message, "bad flag");
        assert!(d.element_id.is_none() && d.location.is_none());
        assert!(d.graph_version.is_none() && d.json_pointer.is_none());
    }

    #[test]
    fn all_lists_usage_error() {
        assert!(DiagnosticCode::ALL.contains(&DiagnosticCode::UsageError));
    }

    #[test]
    fn ac09_all_lists_the_new_codes() {
        for c in [
            DiagnosticCode::SchemaInvalid,
            DiagnosticCode::VersionUnsupported,
            DiagnosticCode::LimitExceeded,
        ] {
            assert!(DiagnosticCode::ALL.contains(&c));
        }
        assert_eq!(DiagnosticCode::ALL.len(), 4);
    }
}
