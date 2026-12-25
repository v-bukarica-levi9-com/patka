//! The Documents page: every source document by group, with a title search.

use crate::html::{escape, page};
use crate::sources::{self, Doc};
use crate::{Context, Errors, Output};

const NO_MATCH: &str = "No document matches";

/// The only script of the site: it filters the list items that are already in the page.
/// It reads the typed text with `.value` and only sets `hidden`; nothing is inserted as HTML.
const SCRIPT: &str = "(function(){\
var input=document.getElementById('doc-search');\
var none=document.getElementById('no-match');\
var groups=document.querySelectorAll('section.doc-group');\
function run(){\
var q=input.value.toLowerCase();var shown=0;\
for(var g=0;g<groups.length;g++){\
var items=groups[g].querySelectorAll('li');var any=false;\
for(var i=0;i<items.length;i++){\
var t=(items[i].getAttribute('data-title')||items[i].textContent).toLowerCase();\
var ok=t.indexOf(q)!==-1;items[i].hidden=!ok;if(ok){any=true;shown++;}}\
groups[g].hidden=!any;}\
none.hidden=shown!==0;}\
input.addEventListener('input',run);run();})();";

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    // Read errors are reported by the document pages; a scratch list avoids duplicates.
    let docs = sources::collect(ctx, &mut Errors::default());
    super::add(
        out,
        errs,
        "documents.html",
        page(0, "Documents", &body(&docs)),
    );
}

fn body(docs: &[Doc]) -> String {
    let mut s = String::from(
        "<p><label for=\"doc-search\">Search titles</label> \
<input type=\"search\" id=\"doc-search\" autocomplete=\"off\"></p>\n",
    );
    s.push_str(&format!("<p id=\"no-match\" hidden>{NO_MATCH}</p>\n"));
    let mut groups: Vec<&str> = Vec::new();
    for d in docs {
        if !groups.contains(&d.group.as_str()) {
            groups.push(&d.group);
        }
    }
    for g in groups {
        s.push_str(&format!(
            "<section class=\"doc-group\"><h2>{}</h2>\n<ul>\n",
            escape(g)
        ));
        for d in docs.iter().filter(|d| d.group == g) {
            let title = escape(&d.title);
            s.push_str(&format!(
                "<li data-title=\"{title}\"><a href=\"{}\">{title}</a></li>\n",
                escape(&d.page)
            ));
        }
        s.push_str("</ul></section>\n");
    }
    s.push_str(&format!("<script>{SCRIPT}</script>\n"));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(group: &str, path: &str, title: &str) -> Doc {
        Doc {
            group: group.into(),
            path: path.into(),
            page: sources::page_path(path),
            title: title.into(),
            front: vec![],
            body_text: String::new(),
            body_line: 1,
        }
    }

    fn sample() -> Vec<Doc> {
        vec![
            doc(
                "ADRs",
                "adr/use-rust.md",
                "Use Rust for the toolchain core and the CLI",
            ),
            doc(
                "Decisions",
                ".factory9/decisions/d-31-code-layout-and-layers.md",
                "D-31 Foundation: code layout and layers",
            ),
            doc("Knowledge", "glossary.md", "Glossary"),
        ]
    }

    /// AC-06: the static list has every document once, under its group, and nothing else.
    #[test]
    fn ac06_static_list_has_each_doc_once() {
        let html = body(&sample());
        assert_eq!(html.matches("<li ").count(), 3);
        assert_eq!(html.matches("<h2>").count(), 3);
        for t in [
            "Use Rust for the toolchain core and the CLI",
            "D-31 Foundation: code layout and layers",
            "Glossary",
        ] {
            assert_eq!(html.matches(&format!(">{t}</a>")).count(), 1, "{t}");
        }
        assert!(html.contains("<h2>ADRs</h2>"));
        assert!(html.contains("href=\"docs/adr/use-rust.html\""));
        assert!(html.contains("href=\"docs/factory9/decisions/d-31-code-layout-and-layers.html\""));
    }

    /// AC-06: search field, label and the hidden no-match text.
    #[test]
    fn ac06_search_field_and_no_match() {
        let html = body(&sample());
        assert!(html.contains("<label for=\"doc-search\">"));
        assert!(html.contains("<input type=\"search\" id=\"doc-search\""));
        assert!(html.contains("<p id=\"no-match\" hidden>No document matches</p>"));
        // With JavaScript off the list items carry no hidden attribute.
        assert!(!html.contains("<li data-title=\"Glossary\" hidden"));
    }

    /// NFR-02: the script makes no request and inserts no HTML.
    #[test]
    fn nfr02_script_is_local_and_safe() {
        for bad in [
            "fetch",
            "XMLHttpRequest",
            "import(",
            "innerHTML",
            "insertAdjacentHTML",
            "document.write",
        ] {
            assert!(!SCRIPT.contains(bad), "{bad}");
        }
        assert_eq!(body(&sample()).matches("<script>").count(), 1);
    }

    /// AC-06: a title with markup is escaped.
    #[test]
    fn ac06_title_is_escaped() {
        let html = body(&[doc("ADRs", "a.md", "<b>x</b>")]);
        assert!(html.contains("&lt;b&gt;x&lt;/b&gt;"));
        assert!(!html.contains("<b>x</b>"));
    }
}
