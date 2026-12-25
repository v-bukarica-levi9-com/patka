//! Errors of the site build.

use std::fmt;
use std::path::PathBuf;

/// One problem in one source file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceError {
    pub file: String,
    pub line: Option<usize>,
    pub message: String,
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{}: {}", self.file, line, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

/// Why `build` failed.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("{} source error(s)", .0.len())]
    Source(Vec<SourceError>),
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
}

/// Collects every source error so one run reports them all.
#[derive(Debug, Default)]
pub struct Errors(Vec<SourceError>);

impl Errors {
    #[allow(dead_code)] // first caller: the page builders of T2
    pub fn push(&mut self, file: &str, line: Option<usize>, message: impl Into<String>) {
        self.0.push(SourceError {
            file: file.to_string(),
            line,
            message: message.into(),
        });
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Sorted by file, then line, then message.
    pub fn into_sorted(mut self) -> Vec<SourceError> {
        self.0.sort();
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_sort_by_file_line_message_and_display() {
        let mut e = Errors::default();
        e.push("b.md", None, "z");
        e.push("a.md", Some(3), "y");
        e.push("a.md", Some(2), "x");
        assert_eq!(e.len(), 3);
        let s: Vec<String> = e.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(s, ["a.md:2: x", "a.md:3: y", "b.md: z"]);
    }
}
