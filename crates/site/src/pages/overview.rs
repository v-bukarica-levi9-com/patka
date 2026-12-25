//! The Overview page: four parts of the README, the built count and links to the other pages.

use crate::html::page;
use crate::links;
use crate::markdown::{self, Link};
use crate::roadmap::built_count;
use crate::sources::{self, Doc};
use crate::{Context, Errors, Output};

const README: &str = "README.md";

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    let Ok(text) = std::fs::read_to_string(ctx.repo_root.join(README)) else {
        errs.push(README, None, "cannot read file");
        return;
    };
    // The Documents page reports the errors of reading the sources.
    let docs = sources::collect(ctx, &mut Errors::default());
    let parts = match parts(&text) {
        Ok(p) => p,
        Err(missing) => {
            for heading in missing {
                errs.push(README, None, format!("missing section '{heading}'"));
            }
            return;
        }
    };
    let mut body = String::new();
    for (title, lines, first_line) in &parts {
        if let Some(t) = title {
            body.push_str(&format!("<h2>{t}</h2>\n"));
        }
        body.push_str(&render_part(ctx, &docs, lines, *first_line));
    }
    body.push_str(&footer(ctx));
    super::add(out, errs, "index.html", page(0, "Overview", &body));
}

fn render_part(ctx: &Context, docs: &[Doc], text: &str, first_line: usize) -> String {
    // README.md is always a source document, so its page (pages/document.rs) reports these link
    // errors with the same lines; Overview resolves the links the same way but does not repeat them.
    let mut errors = Errors::default();
    markdown::render(text, first_line, &mut |target: &str, line: usize| -> Link {
        links::resolve(
            &ctx.repo_root,
            docs,
            README,
            "index.html",
            target,
            line,
            &mut errors,
        )
    })
}

fn footer(ctx: &Context) -> String {
    let (built, all) = built_count(&ctx.rows);
    format!(
        "<p>Built: {built} of {all}</p>\n<ul>\n\
         <li><a href=\"architecture.html\">Architecture</a></li>\n\
         <li><a href=\"flows.html\">Flows</a></li>\n\
         <li><a href=\"data.html\">Data</a></li>\n\
         <li><a href=\"progress.html\">Progress</a></li>\n\
         <li><a href=\"documents.html\">Documents</a></li>\n</ul>\n"
    )
}

/// A cut of the README: heading to show, text, and the file line of its first line.
type Part = (Option<&'static str>, String, usize);

/// Cuts the four parts. `Err` lists the missing headings.
fn parts(readme: &str) -> Result<Vec<Part>, Vec<&'static str>> {
    let lines: Vec<(usize, &str, bool)> = markdown::lines_outside_code(readme);
    // Heading lines outside code: (index, line).
    let heading = |i: usize| {
        let (_, l, code) = lines[i];
        if code { None } else { markdown::heading_of(l) }
    };
    let find = |level: usize, text: &str| {
        (0..lines.len()).position(|i| heading(i).is_some_and(|(lv, t)| lv == level && t == text))
    };
    let next = |from: usize, ends: &dyn Fn(usize, &str) -> bool| {
        (from..lines.len())
            .find(|&i| heading(i).is_some_and(|(lv, t)| ends(lv, t)))
            .unwrap_or(lines.len())
    };
    let cut = |start: usize, end: usize| -> (String, usize) {
        let text: Vec<&str> = lines[start..end].iter().map(|(_, l, _)| *l).collect();
        let first = lines.get(start).map_or(1, |(n, _, _)| *n);
        (format!("{}\n", text.join("\n")), first)
    };
    let mut result: Vec<Part> = Vec::new();
    let mut missing = Vec::new();

    let first_h2 = next(0, &|lv, _| lv == 2);
    let start = usize::from(heading(0).is_some_and(|(lv, _)| lv == 1));
    let (t, n) = cut(start.min(first_h2), first_h2);
    result.push((None, t, n));

    type Ends = &'static dyn Fn(usize, &str) -> bool;
    let sections: [(&'static str, Ends); 3] = [
        ("People and systems", &|lv, _| lv == 2),
        ("The language", &|lv, _| lv == 2 || lv == 3),
        ("Status", &|lv, t| lv == 3 && t == "The plan"),
    ];
    for (name, ends) in sections {
        match find(2, name) {
            Some(i) => {
                let end = next(i + 1, ends);
                let (t, n) = cut(i + 1, end);
                result.push((Some(name), t, n));
            }
            None => missing.push(name),
        }
    }
    if missing.is_empty() {
        Ok(result)
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const README_TEXT: &str = "# Title\n\nPurpose text.\n\n## People and systems\n\nPeople text.\n\n\
## The language\n\nLanguage text.\n\n### Sub\n\nSub text.\n\n## Status\n\nStatus text.\n\n```\n### The plan\n```\n\n\
### The plan\n\nPlan text.\n";

    fn html(text: &str) -> Result<String, Vec<&'static str>> {
        let ps = parts(text)?;
        let mut s = String::new();
        for (_, t, n) in ps {
            s.push_str(&markdown::render(&t, n, &mut |_, _| Link::Text));
        }
        Ok(s)
    }

    #[test]
    fn ac15_four_parts_in_order_and_plan_absent() {
        let h = html(README_TEXT).unwrap();
        let at = |s: &str| h.find(s).unwrap_or_else(|| panic!("{s}"));
        assert!(!h.contains("Title"));
        assert!(at("Purpose text") < at("People text"));
        assert!(at("People text") < at("Language text"));
        assert!(at("Language text") < at("Status text"));
        assert!(!h.contains("Sub text"));
        assert!(!h.contains("Plan text"));
    }

    #[test]
    fn ac15_each_missing_heading_is_named() {
        for name in ["People and systems", "The language", "Status"] {
            let text = README_TEXT.replace(&format!("## {name}\n"), "");
            assert_eq!(parts(&text).err().unwrap(), vec![name]);
        }
    }

    #[test]
    fn ac15_heading_inside_tilde_block_with_backticks_is_not_found() {
        let text = README_TEXT.replace("## Status\n", "~~~\n```\n## Status\n~~~\n");
        assert_eq!(parts(&text).err().unwrap(), vec!["Status"]);
    }

    #[test]
    fn ac15_missing_section_error_line() {
        let dir = std::env::temp_dir().join(format!("site-overview-ac15-{}", std::process::id()));
        let site = dir.join("site");
        std::fs::create_dir_all(&dir).unwrap();
        let text = README_TEXT.replace("## People and systems\n", "");
        std::fs::write(dir.join("README.md"), text).unwrap();
        let ctx = sources::tests::ctx(&dir, &[]);
        let (mut out, mut errs) = (Output::default(), Errors::default());
        render(&ctx, &mut out, &mut errs);
        let errors = errs.into_sorted();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].to_string(),
            "README.md: missing section 'People and systems'"
        );
        assert_eq!(out.write_to(&site).unwrap(), 0);
        assert!(!site.join("index.html").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ac07_overview_broken_link_reported_once() {
        let text = README_TEXT.replace("People text.", "People [x](docs/missing.md) text.");
        let dir = sources::tests::fixture("overview-ac07", &[("README.md", &text)]);
        let ctx = sources::tests::ctx(&dir, &[("README.md", &["README.md"])]);
        let (mut out, mut errs) = (Output::default(), Errors::default());
        render(&ctx, &mut out, &mut errs);
        super::super::document::render(&ctx, &mut out, &mut errs);
        let line = text
            .lines()
            .position(|l| l.contains("docs/missing.md"))
            .unwrap()
            + 1;
        let lines: Vec<String> = errs.into_sorted().iter().map(|e| e.to_string()).collect();
        assert_eq!(
            lines,
            vec![format!("README.md:{line}: broken link 'docs/missing.md'")]
        );
        out.write_to(&dir.join("site")).unwrap();
        let html = std::fs::read_to_string(dir.join("site/index.html")).unwrap();
        assert!(html.contains("x") && !html.contains("missing.md"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn built_count_shows() {
        let dir = std::env::temp_dir().join(format!("site-overview-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("README.md"), README_TEXT).unwrap();
        let ctx = sources::tests::ctx(&dir, &[]);
        let (mut out, mut errs) = (Output::default(), Errors::default());
        render(&ctx, &mut out, &mut errs);
        assert_eq!(errs.len(), 0);
        let f = footer(&ctx);
        assert!(f.contains("Built: 0 of 0"));
        assert!(f.contains("progress.html"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
