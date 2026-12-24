//! Errors of the CLI.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("cannot write the output: {0}")]
    Write(#[from] std::io::Error),
    #[error("cannot serialise the output: {0}")]
    Serialise(#[from] serde_json::Error),
}
