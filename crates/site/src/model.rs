//! The architecture model read from `docs/architecture-model.toml`.

use std::collections::HashSet;
use std::path::{Component, Path};

use serde::Deserialize;

use crate::error::Errors;
use crate::roadmap;

pub(crate) const MODEL_FILE: &str = "docs/architecture-model.toml";

/// The parts of the model file the site reads so far.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Model {
    pub sources: Sources,
    pub progress: Progress,
    #[serde(default)]
    pub element: Vec<Element>,
    #[serde(default)]
    pub relationship: Vec<Relationship>,
    #[serde(default)]
    pub view: Vec<View>,
    #[serde(default)]
    pub flow: Vec<Flow>,
    #[serde(default)]
    pub data: Vec<Data>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ElementKind {
    Person,
    System,
    External,
    Container,
    Component,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Element {
    pub id: String,
    pub name: String,
    pub kind: ElementKind,
    pub parent: Option<String>,
    pub description: String,
    pub path: Option<String>,
    #[serde(default)]
    pub rows: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Relationship {
    pub from: String,
    pub to: String,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ViewKind {
    Context,
    Container,
    Component,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct View {
    pub id: String,
    pub title: String,
    pub kind: ViewKind,
    pub elements: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Flow {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub step: Vec<Step>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Step {
    pub name: String,
    pub element: String,
    pub text: String,
    #[serde(default)]
    pub rows: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Data {
    pub name: String,
    pub schema: String,
    pub row: String,
    pub readme_section: String,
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

/// Reports every error of the model, one line each.
pub(crate) fn check(model: &Model, repo_root: &Path, rows: &[roadmap::Row], errs: &mut Errors) {
    let mut e = |msg: String| errs.push(MODEL_FILE, None, msg);
    let ids: HashSet<&str> = model.element.iter().map(|x| x.id.as_str()).collect();
    let row_ok = |r: &String| rows.iter().any(|x| &x.id == r);
    let unique = |what: &str, all: Vec<&str>, e: &mut dyn FnMut(String)| {
        let mut seen = HashSet::new();
        for id in all {
            if !seen.insert(id) {
                e(format!("duplicate {what} id '{id}'"));
            }
        }
    };
    unique(
        "element",
        model.element.iter().map(|x| x.id.as_str()).collect(),
        &mut e,
    );
    unique(
        "view",
        model.view.iter().map(|x| x.id.as_str()).collect(),
        &mut e,
    );
    unique(
        "flow",
        model.flow.iter().map(|x| x.id.as_str()).collect(),
        &mut e,
    );
    for r in &model.relationship {
        for end in [&r.from, &r.to] {
            if !ids.contains(end.as_str()) {
                e(format!(
                    "relationship {} -> {}: unknown element '{end}'",
                    r.from, r.to
                ));
            }
        }
    }
    for v in &model.view {
        for x in v.elements.iter().filter(|x| !ids.contains(x.as_str())) {
            e(format!("view '{}': unknown element '{x}'", v.id));
        }
    }
    for f in &model.flow {
        for s in &f.step {
            if !ids.contains(s.element.as_str()) {
                e(format!(
                    "flow '{}' step '{}': unknown element '{}'",
                    f.id, s.name, s.element
                ));
            }
            for r in s.rows.iter().filter(|r| !row_ok(r)) {
                e(format!(
                    "flow '{}' step '{}': unknown roadmap row '{r}'",
                    f.id, s.name
                ));
            }
        }
    }
    for x in &model.element {
        if let Some(p) = x.parent.as_deref().filter(|p| !ids.contains(p)) {
            e(format!("element '{}': unknown parent '{p}'", x.id));
        }
        if let Some(p) = &x.path
            && !path_exists_inside(repo_root, p)
        {
            e(format!("element '{}': path '{p}' does not exist", x.id));
        }
        for r in x.rows.iter().filter(|r| !row_ok(r)) {
            e(format!("element '{}': unknown roadmap row '{r}'", x.id));
        }
    }
    if !stays_inside(&model.progress.changes) {
        e(format!(
            "progress: path '{}' leaves the repository",
            model.progress.changes
        ));
    }
    for d in &model.data {
        if !stays_inside(&d.schema) {
            e(format!(
                "data '{}': path '{}' leaves the repository",
                d.name, d.schema
            ));
        }
        if !row_ok(&d.row) {
            e(format!(
                "data '{}': unknown roadmap row '{}'",
                d.name, d.row
            ));
        }
    }
}

/// True when `path` is relative and has only normal or `.` components (THR-02).
pub(crate) fn stays_inside(path: &str) -> bool {
    Path::new(path)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// True when the relative `path` exists and, with symlinks resolved, stays inside
/// `root` (THR-02). A failed canonicalisation is false.
pub(crate) fn path_exists_inside(root: &Path, path: &str) -> bool {
    if !stays_inside(path) {
        return false;
    }
    match (root.join(path).canonicalize(), root.canonicalize()) {
        (Ok(full), Ok(base)) => full.starts_with(base),
        _ => false,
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

    #[cfg(unix)]
    #[test]
    fn thr02_path_exists_inside_follows_symlinks() {
        let pid = std::process::id();
        let d = root_with("symlink", None);
        let out = std::env::temp_dir().join(format!("site-model-symlink-out-{pid}"));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("secret.md"), "x").unwrap();
        std::fs::write(d.join("docs/in.md"), "x").unwrap();
        std::os::unix::fs::symlink(&out, d.join("outlink")).unwrap();
        std::os::unix::fs::symlink(d.join("docs"), d.join("inlink")).unwrap();
        assert!(!path_exists_inside(&d, "outlink/secret.md"));
        assert!(!path_exists_inside(&d, "outlink"));
        assert!(path_exists_inside(&d, "inlink/in.md"));
        assert!(!path_exists_inside(&d, "missing"));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&out);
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
    fn real_model_lists_the_groups_in_order() {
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
                "Knowledge",
                "Work items"
            ]
        );
        assert_eq!(m.progress.changes, "changes/test-domain/patak");
    }

    const BASE: &str =
        "[progress]\nchanges = \"c\"\n[[sources.group]]\nname = \"A\"\npaths = [\"a.md\"]\n";
    const ELS: &str = "[[element]]\nid = \"cli\"\nname = \"Cli\"\nkind = \"container\"\ndescription = \"d\"\n\
        [[element]]\nid = \"model\"\nname = \"Model\"\nkind = \"component\"\nparent = \"cli\"\ndescription = \"d\"\n";

    fn row(id: &str) -> roadmap::Row {
        roadmap::Row {
            id: id.into(),
            feature: "f".into(),
            intent: String::new(),
            depends_on: vec![],
            acs: vec![],
            file: String::new(),
            built: false,
        }
    }

    fn lines(extra: &str) -> Vec<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let model: Model = toml::from_str(&format!("{BASE}{ELS}{extra}")).unwrap();
        let mut errs = Errors::default();
        check(&model, &root, &[row("001"), row("002")], &mut errs);
        errs.into_sorted().iter().map(|e| e.to_string()).collect()
    }

    const F: &str = "docs/architecture-model.toml: ";

    #[test]
    fn ac08_valid_model_gives_no_error() {
        let ok = "[[relationship]]\nfrom = \"cli\"\nto = \"model\"\nlabel = \"l\"\n\
            [[view]]\nid = \"v\"\ntitle = \"V\"\nkind = \"container\"\nelements = [\"cli\"]\n\
            [[flow]]\nid = \"f\"\ntitle = \"F\"\n[[flow.step]]\nname = \"s\"\nelement = \"cli\"\ntext = \"t\"\nrows = [\"001\"]\n\
            [[data]]\nname = \"g\"\nschema = \"s.json\"\nrow = \"002\"\nreadme_section = \"x\"\n";
        assert!(lines(ok).is_empty());
    }

    #[test]
    fn ac08_unknown_relationship_end_and_duplicate_id_give_two_lines() {
        let extra = "[[relationship]]\nfrom = \"cli\"\nto = \"valdate\"\nlabel = \"l\"\n\
            [[element]]\nid = \"model\"\nname = \"M\"\nkind = \"system\"\ndescription = \"d\"\n";
        assert_eq!(
            lines(extra),
            [
                format!("{F}duplicate element id 'model'"),
                format!("{F}relationship cli -> valdate: unknown element 'valdate'"),
            ]
        );
    }

    #[test]
    fn ac08_view_flow_duplicates_and_unknown_elements() {
        let extra = "[[view]]\nid = \"v\"\ntitle = \"V\"\nkind = \"context\"\nelements = [\"nope\"]\n\
            [[view]]\nid = \"v\"\ntitle = \"V\"\nkind = \"context\"\nelements = []\n\
            [[flow]]\nid = \"f\"\ntitle = \"F\"\n[[flow.step]]\nname = \"s\"\nelement = \"zz\"\ntext = \"t\"\n\
            [[flow]]\nid = \"f\"\ntitle = \"F\"\n";
        let l = lines(extra);
        assert!(l.contains(&format!("{F}view 'v': unknown element 'nope'")));
        assert!(l.contains(&format!("{F}flow 'f' step 's': unknown element 'zz'")));
        assert!(l.contains(&format!("{F}duplicate view id 'v'")));
        assert!(l.contains(&format!("{F}duplicate flow id 'f'")));
        assert_eq!(l.len(), 4);
    }

    #[test]
    fn ac08_path_rows_and_parent() {
        let extra = "[[element]]\nid = \"foo\"\nname = \"F\"\nkind = \"system\"\ndescription = \"d\"\npath = \"crates/foo/\"\n\
            [[element]]\nid = \"x\"\nname = \"X\"\nkind = \"system\"\ndescription = \"d\"\nrows = [\"031\"]\nparent = \"gone\"\n\
            [[element]]\nid = \"esc\"\nname = \"E\"\nkind = \"system\"\ndescription = \"d\"\npath = \"../\"\n\
            [[data]]\nname = \"g\"\nschema = \"s\"\nrow = \"099\"\nreadme_section = \"x\"\n";
        let l = lines(extra);
        assert!(l.contains(&format!(
            "{F}element 'foo': path 'crates/foo/' does not exist"
        )));
        assert!(l.contains(&format!("{F}element 'x': unknown roadmap row '031'")));
        assert!(l.contains(&format!("{F}element 'x': unknown parent 'gone'")));
        assert!(l.contains(&format!("{F}element 'esc': path '../' does not exist")));
        assert!(l.contains(&format!("{F}data 'g': unknown roadmap row '099'")));
        assert_eq!(l.len(), 5);
    }

    #[test]
    fn ac08_unknown_kind_is_an_error() {
        let bad = format!(
            "{BASE}[[element]]\nid = \"a\"\nname = \"A\"\nkind = \"thing\"\ndescription = \"d\"\n"
        );
        assert!(toml::from_str::<Model>(&bad).is_err());
    }

    #[test]
    fn ac14_real_model_lists_the_three_data_entries() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut errs = Errors::default();
        let m = load(&root, &mut errs).unwrap();
        let d: Vec<(&str, &str)> = m
            .data
            .iter()
            .map(|d| (d.row.as_str(), d.readme_section.as_str()))
            .collect();
        assert_eq!(
            d,
            [
                ("002", "The graph file"),
                ("007", "The behaviour contract"),
                ("012", "Statuses and checks")
            ]
        );
    }

    #[test]
    fn thr02_data_schema_absolute_path_is_refused() {
        let l = lines(
            "[[data]]\nname = \"g\"\nschema = \"/etc/x.json\"\nrow = \"002\"\nreadme_section = \"x\"\n",
        );
        assert_eq!(
            l,
            [format!(
                "{F}data 'g': path '/etc/x.json' leaves the repository"
            )]
        );
    }

    #[test]
    fn thr02_data_schema_parent_path_is_refused() {
        let l = lines(
            "[[data]]\nname = \"g\"\nschema = \"../../x.json\"\nrow = \"002\"\nreadme_section = \"x\"\n",
        );
        assert_eq!(
            l,
            [format!(
                "{F}data 'g': path '../../x.json' leaves the repository"
            )]
        );
    }

    #[test]
    fn thr02_progress_changes_outside_is_refused() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let model: Model = toml::from_str(
            &format!("{BASE}{ELS}").replace("changes = \"c\"", "changes = \"../c\""),
        )
        .unwrap();
        let mut errs = Errors::default();
        check(&model, &root, &[], &mut errs);
        let l: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(
            l,
            [format!("{F}progress: path '../c' leaves the repository")]
        );
    }
}
