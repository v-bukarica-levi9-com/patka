//! The project-site generator.

mod error;
mod out;

use std::path::{Path, PathBuf};

use error::Errors;
pub use error::{BuildError, SourceError};
use out::Output;

/// What a successful build wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub pages: usize,
}

/// What the page builders read from.
struct Context {
    #[allow(dead_code)]
    repo_root: PathBuf,
}

/// Reads the repository at `repo_root` and writes the site to `out_dir`.
/// Writes nothing when any source error was found.
pub fn build(repo_root: &Path, out_dir: &Path) -> Result<Report, BuildError> {
    let _ctx = Context {
        repo_root: repo_root.to_path_buf(),
    };
    let errors = Errors::default();
    let output = Output::default();
    if errors.len() > 0 {
        return Err(BuildError::Source(errors.into_sorted()));
    }
    let pages = output.write_to(out_dir)?;
    Ok(Report { pages })
}
