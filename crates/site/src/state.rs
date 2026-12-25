//! The built or planned state of a model element or flow step (AC-11).

#![allow(dead_code)] // read by the page builders of later tasks

use std::path::Path;

use crate::model::ElementKind;
use crate::roadmap::Row;
use crate::svg::State;

/// Person, system and external have no state. With `rows`, the part is built
/// when every row is built; without rows, when its `path` exists. A flow step
/// passes `ElementKind::Component` and no path.
pub(crate) fn of(
    kind: ElementKind,
    rows: &[String],
    path: Option<&str>,
    repo_root: &Path,
    roadmap: &[Row],
) -> Option<State> {
    if matches!(
        kind,
        ElementKind::Person | ElementKind::System | ElementKind::External
    ) {
        return None;
    }
    let built = if rows.is_empty() {
        path.is_some_and(|p| repo_root.join(p).exists())
    } else {
        rows.iter()
            .all(|r| roadmap.iter().any(|x| &x.id == r && x.built))
    };
    Some(if built { State::Built } else { State::Planned })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Errors;
    use crate::{layers, model, roadmap};

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn row(id: &str, built: bool) -> Row {
        Row {
            id: id.into(),
            feature: "f".into(),
            intent: String::new(),
            depends_on: vec![],
            acs: vec![],
            file: String::new(),
            built,
        }
    }

    fn st(kind: ElementKind, rows: &[&str], path: Option<&str>) -> Option<State> {
        let rows: Vec<String> = rows.iter().map(|s| s.to_string()).collect();
        let roadmap = [row("001", true), row("003", false), row("024", false)];
        of(kind, &rows, path, &root(), &roadmap)
    }

    #[test]
    fn ac11_state_example_table() {
        use ElementKind::*;
        // validate: stub folder exists, row not built
        assert_eq!(
            st(Component, &["003"], Some("crates/validate/")),
            Some(State::Planned)
        );
        assert_eq!(
            st(Container, &["001"], Some("crates/cli/")),
            Some(State::Built)
        );
        assert_eq!(st(Component, &["024"], None), Some(State::Planned));
        assert_eq!(st(Component, &[], Some("crates/site/")), Some(State::Built));
        assert_eq!(st(Component, &[], None), Some(State::Planned));
        assert_eq!(st(Person, &[], None), None);
        assert_eq!(st(System, &["001"], None), None);
        assert_eq!(st(External, &[], None), None);
        // one unbuilt row among several keeps it planned
        assert_eq!(st(Component, &["001", "003"], None), Some(State::Planned));
        assert_eq!(st(Component, &["999"], None), Some(State::Planned));
    }

    #[test]
    fn ac08_ac09_ac11_real_model_loads_and_only_three_are_built() {
        let root = root();
        let mut errs = Errors::default();
        let m = model::load(&root, &mut errs).unwrap();
        let rows = roadmap::load(&root, &m.progress, &mut errs);
        model::check(&m, &root, &rows, &mut errs);
        let md = std::fs::read_to_string(root.join("architecture.md")).unwrap();
        let (crates, _) = layers::parse(&md);
        let els: Vec<_> = m
            .element
            .iter()
            .map(|e| (e.id.clone(), e.path.clone()))
            .collect();
        layers::check_crates(&crates, &els, &mut errs);
        let lines: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert!(lines.is_empty(), "{lines:?}");
        let mut built: Vec<&str> = m
            .element
            .iter()
            .filter(|e| of(e.kind, &e.rows, e.path.as_deref(), &root, &rows) == Some(State::Built))
            .map(|e| e.id.as_str())
            .collect();
        built.sort();
        assert_eq!(built, ["cli", "site", "workspace"]);
        assert_eq!(
            m.element
                .iter()
                .filter(|e| e.parent.as_deref() == Some("workspace"))
                .count(),
            14
        );
    }
}
