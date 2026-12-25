//! The project-site generator.

mod error;
mod frontmatter;
mod html;
mod layers;
mod links;
mod markdown;
mod model;
mod out;
mod pages;
mod roadmap;
mod sources;
mod state;
mod svg;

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
    #[allow(dead_code)]
    model: model::Model,
    #[allow(dead_code)]
    rows: Vec<roadmap::Row>,
    /// The crate rows of the Layer rules table of `architecture.md`.
    #[allow(dead_code)]
    crates: Vec<layers::CrateRow>,
    /// The may-use arrows (from, to) of the same table.
    #[allow(dead_code)]
    arrows: Vec<(String, String)>,
}

/// Reads the repository at `repo_root` and writes the site to `out_dir`.
/// Writes nothing when any source error was found.
pub fn build(repo_root: &Path, out_dir: &Path) -> Result<Report, BuildError> {
    let mut errors = Errors::default();
    let Some(model) = model::load(repo_root, &mut errors) else {
        return Err(BuildError::Source(errors.into_sorted()));
    };
    let rows = roadmap::load(repo_root, &model.progress, &mut errors);
    model::check(&model, repo_root, &rows, &mut errors);
    let (crates, arrows) = match std::fs::read_to_string(repo_root.join("architecture.md")) {
        Ok(text) => layers::parse(&text),
        Err(_) => {
            errors.push("architecture.md", None, "not found");
            (Vec::new(), Vec::new())
        }
    };
    let elements: Vec<(String, Option<String>)> = model
        .element
        .iter()
        .map(|e| (e.id.clone(), e.path.clone()))
        .collect();
    layers::check_crates(&crates, &elements, &mut errors);
    let ctx = Context {
        repo_root: repo_root.to_path_buf(),
        model,
        rows,
        crates,
        arrows,
    };
    let mut output = Output::default();
    pages::render_all(&ctx, &mut output, &mut errors);
    if errors.len() > 0 {
        return Err(BuildError::Source(errors.into_sorted()));
    }
    let pages = output.write_to(out_dir)?;
    Ok(Report { pages })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_writes_the_six_top_pages_and_a_page_per_document() {
        let dir = std::env::temp_dir().join(format!("site-build-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let report = build(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), &dir).unwrap();
        assert!(
            report.pages > 6,
            "the six top pages and one page per document"
        );
        for f in [
            "index",
            "architecture",
            "flows",
            "data",
            "progress",
            "documents",
        ] {
            assert!(dir.join(format!("{f}.html")).is_file(), "{f}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
