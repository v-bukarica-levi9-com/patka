//! The source documents: the files the model's `[[sources.group]]` paths name.

#![allow(dead_code)] // read by the page builders of later tasks

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::{Context, Errors, frontmatter, markdown};

/// One source document, read once.
#[derive(Debug, Clone)]
pub(crate) struct Doc {
    pub group: String,
    /// Repo-relative, with `/`.
    pub path: String,
    /// The page path under the site, for example `docs/architecture.html`.
    pub page: String,
    pub title: String,
    pub front: Vec<(String, String)>,
    pub body_text: String,
    /// 1-based file line of the body's first line.
    pub body_line: usize,
}

/// Lists and reads every source document: group order, then path; each file once.
pub(crate) fn collect(ctx: &Context, errs: &mut Errors) -> Vec<Doc> {
    let mut seen = HashSet::new();
    let mut docs = Vec::new();
    for group in &ctx.model.sources.group {
        let mut paths = Vec::new();
        for pattern in &group.paths {
            expand(&ctx.repo_root, pattern, &mut paths);
        }
        paths.sort();
        paths.dedup();
        for path in paths {
            if !seen.insert(path.clone()) {
                continue;
            }
            match fs::read_to_string(ctx.repo_root.join(&path)) {
                Ok(text) => docs.push(make_doc(&group.name, path, &text)),
                Err(e) => errs.push(&path, None, format!("cannot read file: {e}")),
            }
        }
    }
    docs
}

fn make_doc(group: &str, path: String, text: &str) -> Doc {
    let (front, body, body_line) = frontmatter::split(text);
    let title = markdown::first_h1(body)
        .or_else(|| frontmatter::get(&front, "title").map(str::to_string))
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| file_stem(&path));
    Doc {
        group: group.to_string(),
        page: page_path(&path),
        path,
        title,
        front,
        body_text: body.to_string(),
        body_line,
    }
}

fn file_stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".md").unwrap_or(name).to_string()
}

/// `docs/` + the path with `.md` -> `.html` and a leading `.` of each folder dropped.
pub(crate) fn page_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let (name, folders) = parts.split_last().unwrap_or((&"", &[]));
    let mut out = String::from("docs/");
    for f in folders {
        out.push_str(f.strip_prefix('.').unwrap_or(f));
        out.push('/');
    }
    out.push_str(name.strip_suffix(".md").unwrap_or(name));
    out.push_str(".html");
    out
}

/// Adds the `.md` files the pattern names. `*` is one folder level, `**` any depth.
fn expand(root: &Path, pattern: &str, out: &mut Vec<String>) {
    let mut segs: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
    if segs.last() == Some(&"**") {
        segs.push("*");
    }
    walk(root, "", &segs, out);
}

fn walk(root: &Path, dir: &str, segs: &[&str], out: &mut Vec<String>) {
    let Some((seg, rest)) = segs.split_first() else {
        return;
    };
    if *seg == "**" {
        walk(root, dir, rest, out);
    }
    let Ok(entries) = fs::read_dir(root.join(dir)) else {
        return;
    };
    for entry in entries.flatten() {
        let (Ok(kind), Some(name)) = (
            entry.file_type(),
            entry.file_name().to_str().map(String::from),
        ) else {
            continue;
        };
        let rel = if dir.is_empty() {
            name.clone()
        } else {
            format!("{dir}/{name}")
        };
        if kind.is_dir() && *seg == "**" {
            walk(root, &rel, segs, out);
        } else if *seg != "**" && glob(seg, &name) {
            if rest.is_empty() {
                if kind.is_file() && name.ends_with(".md") {
                    out.push(rel);
                }
            } else if kind.is_dir() {
                walk(root, &rel, rest, out);
            }
        }
    }
}

/// Matches one path segment; `*` stands for any run of characters.
fn glob(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == name;
    }
    let first = parts[0];
    let last = parts[parts.len() - 1];
    if name.len() < first.len() + last.len() || !name.starts_with(first) || !name.ends_with(last) {
        return false;
    }
    let mut at = first.len();
    let end = name.len() - last.len();
    for mid in &parts[1..parts.len() - 1] {
        match name[at..end].find(mid) {
            Some(i) => at += i + mid.len(),
            None => return false,
        }
    }
    true
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::{Group, Model, Progress, Sources};

    /// Builds a fixture tree under the temp folder; removed by the caller.
    pub(crate) fn fixture(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("site-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for (p, text) in files {
            let f = d.join(p);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, text).unwrap();
        }
        d
    }

    pub(crate) fn ctx(root: &Path, groups: &[(&str, &[&str])]) -> Context {
        Context {
            repo_root: root.to_path_buf(),
            model: Model {
                sources: Sources {
                    group: groups
                        .iter()
                        .map(|(n, p)| Group {
                            name: n.to_string(),
                            paths: p.iter().map(|s| s.to_string()).collect(),
                        })
                        .collect(),
                },
                progress: Progress {
                    changes: "changes".into(),
                },
                element: Vec::new(),
                relationship: Vec::new(),
                view: Vec::new(),
                flow: Vec::new(),
                data: Vec::new(),
            },
            rows: Vec::new(),
            crates: Vec::new(),
            arrows: Vec::new(),
        }
    }

    const FILES: &[(&str, &str)] = &[
        ("README.md", "---\ntitle: Front\n---\n# Heading wins\n"),
        (
            "architecture.md",
            "---\ntitle: Front title\n---\nno heading\n",
        ),
        ("glossary.md", "just text\n"),
        ("empty.md", ""),
        ("adr/use-rust.md", "# Use Rust\n"),
        ("adr/notes.txt", "x"),
        (".factory9/decisions/d-31-x.md", "# D31\n"),
        ("docs/diagnostics.md", "# Diag\n"),
        ("AGENTS.md", "# Agents\n"),
        ("changes/a/spec.md", "# Spec\n"),
        ("knowledge/x/y/deep.md", "# Deep\n"),
    ];

    #[test]
    fn ac04_titles_and_pages() {
        let d = fixture("titles", FILES);
        let c = ctx(
            &d,
            &[(
                "Project",
                &["README.md", "architecture.md", "glossary.md", "empty.md"],
            )],
        );
        let mut errs = Errors::default();
        let docs = collect(&c, &mut errs);
        assert_eq!(errs.len(), 0);
        let t: Vec<(&str, &str)> = docs
            .iter()
            .map(|d| (d.path.as_str(), d.title.as_str()))
            .collect();
        assert_eq!(
            t,
            [
                ("README.md", "Heading wins"),
                ("architecture.md", "Front title"),
                ("empty.md", "empty"),
                ("glossary.md", "glossary"),
            ]
        );
        assert_eq!(docs[1].page, "docs/architecture.html");
        assert_eq!(docs[0].front[0].0, "title");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn ac04_each_file_once_and_only_listed_groups() {
        let d = fixture("once", FILES);
        let c = ctx(
            &d,
            &[
                ("Project", &["README.md"]),
                ("Decisions", &[".factory9/decisions/*.md"]),
                ("ADRs", &["adr/*.md", "README.md"]),
                ("Knowledge", &["knowledge/**/*.md"]),
            ],
        );
        let mut errs = Errors::default();
        let docs = collect(&c, &mut errs);
        let p: Vec<(&str, &str)> = docs
            .iter()
            .map(|d| (d.group.as_str(), d.path.as_str()))
            .collect();
        assert_eq!(
            p,
            [
                ("Project", "README.md"),
                ("Decisions", ".factory9/decisions/d-31-x.md"),
                ("ADRs", "adr/use-rust.md"),
                ("Knowledge", "knowledge/x/y/deep.md"),
            ]
        );
        assert_eq!(docs[1].page, "docs/factory9/decisions/d-31-x.html");
        for hidden in ["docs/diagnostics.md", "AGENTS.md", "changes/a/spec.md"] {
            assert!(docs.iter().all(|d| d.path != hidden), "{hidden}");
        }
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn unreadable_file_is_a_source_error() {
        let d = fixture("unreadable", &[("bad.md", "x")]);
        fs::write(d.join("bad.md"), [0xff, 0xfe, 0xfd]).unwrap();
        let c = ctx(&d, &[("P", &["bad.md"])]);
        let mut errs = Errors::default();
        assert!(collect(&c, &mut errs).is_empty());
        assert!(
            errs.into_sorted()[0]
                .to_string()
                .starts_with("bad.md: cannot read")
        );
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn glob_matches_stars() {
        assert!(glob("*.md", "a.md"));
        assert!(glob("a*c*e", "abcde"));
        assert!(!glob("a*c", "ab"));
        assert!(glob("x.md", "x.md"));
    }
}
