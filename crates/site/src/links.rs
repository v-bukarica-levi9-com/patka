//! Resolution of relative links between source documents (AC-07, THR-02).

use std::path::Path;

use crate::Errors;
use crate::markdown::Link;
use crate::sources::Doc;

/// Turns the link `target` found at `line` of `from_doc_path` into an href.
/// A broken link is a source error and shows as text.
pub(crate) fn resolve(
    repo_root: &Path,
    docs: &[Doc],
    from_doc_path: &str,
    from_page: &str,
    target: &str,
    line: usize,
    errs: &mut Errors,
) -> Link {
    let (path_part, anchor) = match target.split_once('#') {
        Some((p, a)) => (p, Some(a)),
        None => (target, None),
    };
    let Some(path) = normalise(from_doc_path, path_part) else {
        return broken(errs, from_doc_path, line, target);
    };
    let anchor = anchor.map(|a| format!("#{a}")).unwrap_or_default();
    if let Some(doc) = docs.iter().find(|d| d.path == path) {
        return Link::Href(format!("{}{anchor}", rel_href(from_page, &doc.page)));
    }
    if !crate::model::path_exists_inside(repo_root, &path) {
        return broken(errs, from_doc_path, line, target);
    }
    // The site lives at <repo>/target/site (A-07): go up to the repository root.
    let ups = "../".repeat(from_page.matches('/').count() + 2);
    Link::Href(format!("{ups}{path}{anchor}"))
}

fn broken(errs: &mut Errors, file: &str, line: usize, target: &str) -> Link {
    errs.push(file, Some(line), format!("broken link '{target}'"));
    Link::Text
}

/// Joins `target` to the folder of `from`, lexically. `None` when it is absolute
/// or leaves the repository root. An empty target is the document itself.
fn normalise(from: &str, target: &str) -> Option<String> {
    if target.is_empty() {
        return Some(from.to_string());
    }
    if target.starts_with('/') || target.contains('\\') {
        return None;
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

/// The relative href from one page path to another, both under the site root.
pub(crate) fn rel_href(from_page: &str, to_page: &str) -> String {
    let from: Vec<&str> = from_page.split('/').collect();
    let to: Vec<&str> = to_page.split('/').collect();
    let from_dirs = &from[..from.len() - 1];
    let common = from_dirs
        .iter()
        .zip(&to[..to.len() - 1])
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = "../".repeat(from_dirs.len() - common);
    out.push_str(&to[common..].join("/"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{collect, tests::ctx, tests::fixture};

    fn href(l: Link) -> Option<String> {
        match l {
            Link::Href(h) => Some(h),
            Link::Text => None,
        }
    }

    #[test]
    fn ac07_rows() {
        let d = fixture(
            "links",
            &[
                ("README.md", "# R\n"),
                ("architecture.md", "# A\n"),
                ("adr/use-rust.md", "# U\n"),
                ("docs/diagnostics.md", "# D\n"),
            ],
        );
        let c = ctx(&d, &[("P", &["README.md", "architecture.md", "adr/*.md"])]);
        let mut errs = Errors::default();
        let docs = collect(&c, &mut errs);
        let mut r = |t: &str| resolve(&d, &docs, "README.md", "docs/README.html", t, 12, &mut errs);
        assert_eq!(href(r("architecture.md")).unwrap(), "architecture.html");
        assert_eq!(
            href(r("adr/use-rust.md#decision")).unwrap(),
            "adr/use-rust.html#decision"
        );
        assert_eq!(
            href(r("docs/diagnostics.md")).unwrap(),
            "../../../docs/diagnostics.md"
        );
        assert!(href(r("docs/missing.md")).is_none());
        assert!(href(r("../../etc/passwd")).is_none());
        assert!(href(r("/etc/passwd")).is_none());
        let lines: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(
            lines,
            [
                "README.md:12: broken link '../../etc/passwd'",
                "README.md:12: broken link '/etc/passwd'",
                "README.md:12: broken link 'docs/missing.md'",
            ]
        );
        let _ = std::fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    fn symlink_fixture(
        name: &str,
        link_to_outside: bool,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        let d = fixture(name, &[("knowledge/k.md", "# K\n"), ("adr/a.md", "# A\n")]);
        let out = std::env::temp_dir().join(format!("{name}-out-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("secret.md"), "s").unwrap();
        let (target, link) = if link_to_outside {
            (out.clone(), d.join("knowledge/outlink"))
        } else {
            (d.join("adr"), d.join("knowledge/inlink"))
        };
        std::os::unix::fs::symlink(target, link).unwrap();
        (d, out)
    }

    #[cfg(unix)]
    #[test]
    fn thr02_symlink_out_of_root_is_broken() {
        let (d, out) = symlink_fixture("links-thr02-symlink", true);
        let mut errs = Errors::default();
        let l = resolve(
            &d,
            &[],
            "knowledge/k.md",
            "docs/knowledge/k.html",
            "outlink/secret.md",
            3,
            &mut errs,
        );
        assert!(href(l).is_none());
        let lines: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(lines, ["knowledge/k.md:3: broken link 'outlink/secret.md'"]);
        let _ = std::fs::remove_dir_all(d);
        let _ = std::fs::remove_dir_all(out);
    }

    #[cfg(unix)]
    #[test]
    fn ac07_symlink_inside_root_is_accepted() {
        let (d, out) = symlink_fixture("links-ac07-symlink", false);
        let mut errs = Errors::default();
        let l = resolve(
            &d,
            &[],
            "knowledge/k.md",
            "docs/knowledge/k.html",
            "inlink/a.md",
            3,
            &mut errs,
        );
        assert_eq!(href(l).unwrap(), "../../../../knowledge/inlink/a.md");
        assert!(errs.into_sorted().is_empty());
        let _ = std::fs::remove_dir_all(d);
        let _ = std::fs::remove_dir_all(out);
    }

    #[test]
    fn rel_href_cases() {
        assert_eq!(rel_href("docs/a.html", "docs/b.html"), "b.html");
        assert_eq!(rel_href("docs/a.html", "docs/adr/b.html"), "adr/b.html");
        assert_eq!(rel_href("docs/adr/a.html", "docs/b.html"), "../b.html");
        assert_eq!(rel_href("index.html", "docs/b.html"), "docs/b.html");
    }
}
