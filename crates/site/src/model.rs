//! The architecture model read from `docs/architecture-model.toml`.

#![allow(dead_code)] // read by the page builders of later tasks

use std::path::Path;

use serde::Deserialize;

use crate::error::Errors;

pub(crate) const MODEL_FILE: &str = "docs/architecture-model.toml";

/// The parts of the model file the site reads so far.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Model {
    pub sources: Sources,
    pub progress: Progress,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Sources {
    pub group: Vec<Group>,
}

/// A named list of source paths: a file or a folder pattern.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Group {
    pub name: String,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Progress {
    /// Folder holding one change folder per built roadmap row.
    pub changes: String,
}

/// Loads the model; any problem is collected in `errs` and gives `None`.
pub(crate) fn load(repo_root: &Path, errs: &mut Errors) -> Option<Model> {
    let Ok(text) = std::fs::read_to_string(repo_root.join(MODEL_FILE)) else {
        errs.push(MODEL_FILE, None, "not found");
        return None;
    };
    match toml::from_str::<Model>(&text) {
        Ok(m) => Some(m),
        Err(e) => {
            let line = e
                .span()
                .map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
            errs.push(MODEL_FILE, line, e.message());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root_with(name: &str, toml: Option<&str>) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("site-model-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("docs")).unwrap();
        if let Some(t) = toml {
            std::fs::write(d.join(MODEL_FILE), t).unwrap();
        }
        d
    }

    fn first_error(errs: Errors) -> String {
        errs.into_sorted()[0].to_string()
    }

    #[test]
    fn ac08_load_ok() {
        let d = root_with(
            "ok",
            Some(
                "[progress]\nchanges = \"c\"\n[[sources.group]]\nname = \"A\"\npaths = [\"a.md\"]\n",
            ),
        );
        let mut errs = Errors::default();
        let m = load(&d, &mut errs).unwrap();
        assert_eq!(errs.len(), 0);
        assert_eq!(m.sources.group[0].paths, ["a.md"]);
        assert_eq!(m.progress.changes, "c");
    }

    #[test]
    fn ac08_missing_file() {
        let d = root_with("missing", None);
        let mut errs = Errors::default();
        assert!(load(&d, &mut errs).is_none());
        assert_eq!(first_error(errs), "docs/architecture-model.toml: not found");
    }

    #[test]
    fn ac08_syntax_error_names_its_line() {
        let d = root_with("syntax", Some("[progress]\nchanges = \"c\"\n\nbad line\n"));
        let mut errs = Errors::default();
        assert!(load(&d, &mut errs).is_none());
        assert!(first_error(errs).starts_with("docs/architecture-model.toml:4: "));
    }

    #[test]
    fn real_model_lists_the_six_groups_in_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut errs = Errors::default();
        let m = load(&root, &mut errs).unwrap();
        let names: Vec<&str> = m.sources.group.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Project",
                "Roadmap",
                "Decisions",
                "ADRs",
                "Capabilities",
                "Knowledge"
            ]
        );
        assert_eq!(m.progress.changes, "changes/test-domain/patak");
    }
}
