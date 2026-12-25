//! The page of each source document: its front matter, then its text (AC-05, AC-07).

use crate::html::{escape, page};
use crate::markdown::{self, Link};
use crate::sources::{self, Doc};
use crate::{Context, Errors, Output, links};

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    let docs = sources::collect(ctx, errs);
    for doc in &docs {
        let depth = doc.page.matches('/').count();
        let body = body(ctx, &docs, doc, errs);
        super::add(out, errs, &doc.page, page(depth, &doc.title, &body));
    }
}

fn body(ctx: &Context, docs: &[Doc], doc: &Doc, errs: &mut Errors) -> String {
    let mut s = front_table(&doc.front);
    if doc.body_text.trim().is_empty() {
        s.push_str("<p>This document is empty.</p>");
        return s;
    }
    let mut resolve = |target: &str, line: usize| -> Link {
        links::resolve(
            &ctx.repo_root,
            docs,
            &doc.path,
            &doc.page,
            target,
            line,
            errs,
        )
    };
    let text = markdown::render(&doc.body_text, doc.body_line, &mut resolve);
    // The page shell already has the one h1 (the title); a heading of the text is a level lower.
    s.push_str(&text.replace("<h1 id=", "<h2 id=").replace("</h1>", "</h2>"));
    s
}

fn front_table(front: &[(String, String)]) -> String {
    if front.is_empty() {
        return String::new();
    }
    let mut s = String::from("<table>\n<tbody>\n");
    for (k, v) in front {
        s.push_str(&format!(
            "<tr><th scope=\"row\">{}</th><td>{}</td></tr>\n",
            escape(k),
            escape(v)
        ));
    }
    s.push_str("</tbody>\n</table>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::tests::{ctx, fixture};
    use std::fs;

    /// Renders the fixture and returns the written site folder and the error lines.
    fn build(
        name: &str,
        files: &[(&str, &str)],
        paths: &[&str],
    ) -> (std::path::PathBuf, Vec<String>) {
        let d = fixture(name, files);
        let c = ctx(&d, &[("G", paths)]);
        let mut out = Output::default();
        let mut errs = Errors::default();
        render(&c, &mut out, &mut errs);
        let _ = fs::remove_dir_all(&d);
        let site = d.with_extension("site");
        let _ = fs::remove_dir_all(&site);
        out.write_to(&site).unwrap();
        let lines = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        (site, lines)
    }

    fn html(site: &std::path::Path, rel: &str) -> String {
        fs::read_to_string(site.join(rel)).unwrap_or_else(|_| panic!("no {rel}"))
    }

    #[test]
    fn ac05_front_matter_table_and_heading() {
        let src = "---\ntitle: \"Layout <b>\"\nstatus: accepted\n---\n# D-31 Code layout\n\ntext\n";
        let (out, errs) = build(
            "doc-front",
            &[(".factory9/decisions/d-31.md", src)],
            &[".factory9/decisions/*.md"],
        );
        assert!(errs.is_empty(), "{errs:?}");
        let h = html(&out, "docs/factory9/decisions/d-31.html");
        assert!(h.contains("<title>D-31 Code layout</title>"), "{h}");
        assert_eq!(h.matches("<h1").count(), 1, "{h}");
        assert!(
            h.contains("<th scope=\"row\">title</th><td>Layout &lt;b&gt;</td>"),
            "{h}"
        );
        assert!(h.contains("<td>accepted</td>"), "{h}");
        assert!(
            h.find("<table").unwrap() < h.find("<p>text</p>").unwrap(),
            "{h}"
        );
        assert!(h.contains("href=\"../../../index.html\""), "{h}");
    }

    #[test]
    fn ac05_without_front_matter_and_empty() {
        let (out, errs) = build(
            "doc-plain",
            &[
                ("a.md", "# A\n\nbody\n"),
                ("e.md", "  \n\n"),
                ("f.md", "---\nk: v\n---\n"),
            ],
            &["*.md"],
        );
        assert!(errs.is_empty(), "{errs:?}");
        let a = html(&out, "docs/a.html");
        assert!(!a.contains("<table"), "{a}");
        assert!(a.contains("<p>body</p>"), "{a}");
        assert!(html(&out, "docs/e.html").contains("This document is empty."));
        let f = html(&out, "docs/f.html");
        assert!(
            f.contains("<td>v</td>") && f.contains("This document is empty."),
            "{f}"
        );
    }

    #[test]
    fn thr01_hostile_text_is_inert() {
        let src = "# T\n\n<script>alert(1)</script>\n\n<img onerror=x>\n\n[j](javascript:x)\n";
        let (out, _) = build("doc-thr01", &[("a.md", src)], &["a.md"]);
        let h = html(&out, "docs/a.html");
        assert!(!h.contains("<script"), "{h}");
        assert!(!h.contains("<img"), "{h}");
        assert!(!h.contains("javascript:"), "{h}");
    }

    #[test]
    fn ac07_broken_link_names_file_and_line() {
        let text = format!("{}[x](docs/missing.md)\n", "\n".repeat(11));
        let (_, errs) = build("doc-broken", &[("README.md", &text)], &["README.md"]);
        assert_eq!(errs, vec!["README.md:12: broken link 'docs/missing.md'"]);
    }

    #[test]
    fn thr02_link_out_of_the_repository_is_broken() {
        let (out, errs) = build(
            "doc-thr02",
            &[("a/b.md", "[p](../../etc/passwd)\n")],
            &["a/b.md"],
        );
        assert_eq!(errs, vec!["a/b.md:1: broken link '../../etc/passwd'"]);
        assert!(!html(&out, "docs/a/b.html").contains("etc/passwd\""));
    }

    #[test]
    fn ac05_real_decision_flow_mapping() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = ctx(&root, &[("Decisions", &[".factory9/decisions/*.md"])]);
        let mut out = Output::default();
        let mut errs = Errors::default();
        render(&c, &mut out, &mut errs);
        let site = std::env::temp_dir().join(format!("site-real-dec-{}", std::process::id()));
        let _ = fs::remove_dir_all(&site);
        out.write_to(&site).unwrap();
        let h = html(
            &site,
            "docs/factory9/decisions/d-80-work-item-outside-the-roadmap.html",
        );
        let _ = fs::remove_dir_all(&site);
        assert!(
            h.contains("<title>Work item outside the roadmap</title>"),
            "{h}"
        );
        assert!(h.contains("Work item outside the roadmap</h1>"), "{h}");
        let mut at = 0;
        for key in ["id", "title", "status", "decision", "decided_by", "date"] {
            let cell = format!("<td>{key}</td>");
            let pos = h[at..]
                .find(&cell)
                .or_else(|| h[at..].find(&format!(">{key}<")));
            assert!(pos.is_some(), "row {key} missing or out of order: {h}");
            at += pos.unwrap();
        }
        assert!(!h.contains("{id"), "{h}");
    }
}
