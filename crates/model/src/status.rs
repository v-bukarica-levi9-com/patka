//! The one status enum of the Statuses pattern.

use serde::{Deserialize, Serialize};

/// The status of a command or a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    Pass,
    Fail,
    Unknown,
    NotRun,
    Error,
    NotApplicable,
}
