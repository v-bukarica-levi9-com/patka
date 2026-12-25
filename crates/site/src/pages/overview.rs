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
        body.push_str(&render_part(ctx, &docs, lines, *first_line, errs));
    }
    body.push_str(&footer(ctx));
    super::add(out, errs, "index.html", page(0, "Overview", &body));
}

fn render_part(
    ctx: &Context,
    docs: &[Doc],
    text: &str,
    first_line: usize,
    errs: &mut Errors,
) -> String {
    let mut errors = Errors::default();
    let html = markdown::render(text, first_line, &mut |target: &str, line: usize| -> Link {
        links::resolve(
            &ctx.repo_root,
            docs,
            README,
            "index.html",
            target,
            line,
            &mut errors,
        )
    });
    for e in errors.into_sorted() {
        errs.push(&e.file, e.line, e.message);
    }
    html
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
    let lines: Vec<(usize, &str, bool)> = fenced(readme);
    // Heading lines outside code: (index, line).
    let find = |prefix: &str, text: &str| {
        lines
            .iter()
            .position(|(_, l, code)| !code && *l == format!("{prefix}{text}"))
    };
    let next = |from: usize, prefixes: &[&str]| {
        lines
            .iter()
            .skip(from)
            .position(|(_, l, code)| !code && prefixes.iter().any(|p| l.starts_with(p)))
            .map_or(lines.len(), |i| i + from)
    };
    let cut = |start: usize, end: usize| -> (String, usize) {
        let text: Vec<&str> = lines[start..end].iter().map(|(_, l, _)| *l).collect();
        let first = lines.get(start).map_or(1, |(n, _, _)| *n);
        (format!("{}\n", text.join("\n")), first)
    };
    let mut result: Vec<Part> = Vec::new();
    let mut missing = Vec::new();

    let first_h2 = next(0, &["## "]);
    let start = usize::from(
        lines
            .first()
            .is_some_and(|(_, l, c)| !c && l.starts_with("# ")),
    );
    let (t, n) = cut(start.min(first_h2), first_h2);
    result.push((None, t, n));

    let sections: [(&'static str, &[&str], &str); 3] = [
        ("People and systems", &["## "], "## "),
        ("The language", &["## ", "### "], "## "),
        ("Status", &["### The plan"], "## "),
    ];
    for (name, ends, prefix) in sections {
        match find(prefix, name) {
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

/// Each line with its 1-based file line and whether it is inside a fenced code block
/// (the fence lines count as code).
fn fenced(text: &str) -> Vec<(usize, &str, bool)> {
    let mut inside = false;
    text.lines()
        .enumerate()
        .map(|(i, l)| {
            let fence = l.trim_start().starts_with("```") || l.trim_start().starts_with("~~~");
            let code = inside || fence;
            if fence {
                inside = !inside;
            }
            (i + 1, l, code)
        })
        .collect()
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
    fn four_parts_in_order_and_plan_absent() {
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
    fn each_missing_heading_is_named() {
        for name in ["People and systems", "The language", "Status"] {
            let text = README_TEXT.replace(&format!("## {name}\n"), "");
            assert_eq!(parts(&text).err().unwrap(), vec![name]);
        }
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
