//! The roadmap rows and their progress.

#![allow(dead_code)] // read by the page builders of later tasks

use std::path::Path;

use crate::error::Errors;
use crate::frontmatter;
use crate::model::Progress;

const ROADMAP_DIR: &str = ".factory9/roadmap";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub id: String,
    pub feature: String,
    pub intent: String,
    pub depends_on: Vec<String>,
    pub acs: Vec<String>,
    /// Repository-relative path of the row's file.
    pub file: String,
    pub built: bool,
}

/// Reads every roadmap row, sorted by id. A row is built when its change
/// folder `<progress.changes>/<id>-<feature>/` exists.
pub(crate) fn load(repo_root: &Path, progress: &Progress, errs: &mut Errors) -> Vec<Row> {
    let mut files: Vec<String> = std::fs::read_dir(repo_root.join(ROADMAP_DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".md"))
        .collect();
    files.sort();
    let mut rows = Vec::new();
    for name in files {
        let file = format!("{ROADMAP_DIR}/{name}");
        let Ok(text) = std::fs::read_to_string(repo_root.join(&file)) else {
            errs.push(&file, None, "cannot read the file");
            continue;
        };
        if let Some(row) = parse(repo_root, progress, &file, &text, errs) {
            rows.push(row);
        }
    }
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    check_depends_on(&rows, errs);
    rows
}

fn parse(
    repo_root: &Path,
    progress: &Progress,
    file: &str,
    text: &str,
    errs: &mut Errors,
) -> Option<Row> {
    let (pairs, _, _) = frontmatter::split(text);
    let get = |k: &str| frontmatter::get(&pairs, k).filter(|v| !v.is_empty());
    let id = get("id");
    let feature = get("feature");
    if id.is_none() {
        errs.push(file, None, "missing 'id'");
    }
    if feature.is_none() {
        errs.push(file, None, "missing 'feature'");
    }
    let (id, feature) = (id?, feature?);
    let folder = repo_root
        .join(&progress.changes)
        .join(format!("{id}-{feature}"));
    let list = |k: &str| get(k).map(frontmatter::list).unwrap_or_default();
    Some(Row {
        id: id.to_string(),
        feature: feature.to_string(),
        intent: get("intent").unwrap_or("").to_string(),
        depends_on: list("depends_on"),
        acs: list("acs"),
        file: file.to_string(),
        built: crate::model::stays_inside(&progress.changes) && folder.is_dir(),
    })
}

fn check_depends_on(rows: &[Row], errs: &mut Errors) {
    for row in rows {
        for dep in &row.depends_on {
            if !rows.iter().any(|r| &r.id == dep) {
                errs.push(&row.file, None, format!("depends_on '{dep}' is not a row"));
            }
        }
    }
}

/// (built rows, all rows).
pub(crate) fn built_count(rows: &[Row]) -> (usize, usize) {
    (rows.iter().filter(|r| r.built).count(), rows.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress() -> Progress {
        Progress {
            changes: "changes/x".into(),
        }
    }

    fn repo(name: &str, rows: &[(&str, &str)], built: &[&str]) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("site-roadmap-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(ROADMAP_DIR)).unwrap();
        for (f, t) in rows {
            std::fs::write(d.join(ROADMAP_DIR).join(f), t).unwrap();
        }
        for b in built {
            std::fs::create_dir_all(d.join("changes/x").join(b)).unwrap();
        }
        d
    }

    #[test]
    fn ac13_state_comes_from_the_change_folder() {
        let d = repo(
            "state",
            &[
                (
                    "002-b.md",
                    "---\nid: \"002\"\nfeature: b\ndepends_on: [\"001\"]\nacs: [AC-1]\n---\n",
                ),
                (
                    "001-a.md",
                    "---\nid: \"001\"\nfeature: a\nintent: \"I\"\n---\n",
                ),
            ],
            &["001-a"],
        );
        let mut errs = Errors::default();
        let rows = load(&d, &progress(), &mut errs);
        assert_eq!(errs.len(), 0);
        assert_eq!(rows[0].id, "001");
        assert!(rows[0].built && !rows[1].built);
        assert_eq!(rows[0].intent, "I");
        assert_eq!(rows[1].depends_on, ["001"]);
        assert_eq!(rows[1].acs, ["AC-1"]);
        assert_eq!(built_count(&rows), (1, 2));
    }

    #[test]
    fn ac13_missing_feature_and_id() {
        let d = repo(
            "missing",
            &[
                ("a.md", "---\nid: \"1\"\n---\n"),
                ("b.md", "---\nfeature: f\n---\n"),
            ],
            &[],
        );
        let mut errs = Errors::default();
        load(&d, &progress(), &mut errs);
        let s: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(
            s,
            [
                ".factory9/roadmap/a.md: missing 'feature'",
                ".factory9/roadmap/b.md: missing 'id'"
            ]
        );
    }

    #[test]
    fn ac13_unknown_depends_on() {
        let d = repo(
            "dep",
            &[(
                "001-a.md",
                "---\nid: \"001\"\nfeature: a\ndepends_on: [\"099\"]\n---\n",
            )],
            &[],
        );
        let mut errs = Errors::default();
        load(&d, &progress(), &mut errs);
        assert_eq!(
            errs.into_sorted()[0].to_string(),
            ".factory9/roadmap/001-a.md: depends_on '099' is not a row"
        );
    }

    #[test]
    fn ac13_real_repository_has_30_rows_and_only_001_built() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut errs = Errors::default();
        let m = crate::model::load(&root, &mut errs).unwrap();
        let rows = load(&root, &m.progress, &mut errs);
        assert_eq!(errs.len(), 0);
        assert_eq!(built_count(&rows), (1, 30));
        assert_eq!(rows.iter().find(|r| r.built).unwrap().id, "001");
        let r9 = rows.iter().find(|r| r.id == "009").unwrap();
        assert_eq!(r9.depends_on, ["003", "006", "010"]);
    }
}
