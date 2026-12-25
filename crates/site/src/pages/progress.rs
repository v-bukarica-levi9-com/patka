//! The Progress page.

use crate::html::{escape, page};
use crate::roadmap::{Row, built_count};
use crate::{Context, Errors, Output};

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(
        out,
        errs,
        "progress.html",
        page(0, "Progress", &body(&ctx.rows)),
    );
}

fn body(rows: &[Row]) -> String {
    let (built, all) = built_count(rows);
    let mut s = format!("<p>Built: {built} of {all}</p>\n");
    s.push_str(
        "<table>\n<thead><tr><th>Id</th><th>Feature</th><th>Intent</th><th>Depends on</th>\
         <th>Acceptance criteria</th><th>State</th></tr></thead>\n<tbody>\n",
    );
    for r in rows {
        s.push_str(&row_html(r));
    }
    s.push_str("</tbody>\n</table>\n");
    s
}

fn row_html(r: &Row) -> String {
    let id = escape(&r.id);
    let deps = r
        .depends_on
        .iter()
        .map(|d| format!("<a href=\"#row-{0}\">{0}</a>", escape(d)))
        .collect::<Vec<_>>()
        .join(", ");
    let acs = r
        .acs
        .iter()
        .map(|a| escape(a))
        .collect::<Vec<_>>()
        .join(", ");
    let state = if r.built { "built" } else { "planned" };
    format!(
        "<tr id=\"row-{id}\"><td>{id}</td><td>{}</td><td>{}</td><td>{deps}</td><td>{acs}</td><td>{state}</td></tr>\n",
        escape(&r.feature),
        escape(&r.intent),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, intent: &str, deps: &[&str], built: bool) -> Row {
        Row {
            id: id.into(),
            feature: format!("f{id}"),
            intent: intent.into(),
            depends_on: deps.iter().map(|d| d.to_string()).collect(),
            acs: vec!["AC-01".into()],
            file: String::new(),
            built,
        }
    }

    fn rows() -> Vec<Row> {
        vec![
            row("001", "one", &[], true),
            row("002", "two <b>bold</b>", &["001"], false),
            row("003", "three", &["001", "002"], false),
        ]
    }

    #[test]
    fn count_order_and_state_text() {
        let b = body(&rows());
        assert!(b.contains("Built: 1 of 3"));
        let (p1, p2, p3) = (
            b.find("id=\"row-001\"").unwrap(),
            b.find("id=\"row-002\"").unwrap(),
            b.find("id=\"row-003\"").unwrap(),
        );
        assert!(p1 < p2 && p2 < p3);
        assert!(b.contains("<td>built</td>"));
        assert!(b.contains("<td>planned</td>"));
    }

    #[test]
    fn depends_on_links() {
        let b = body(&rows());
        assert!(b.contains("<a href=\"#row-001\">001</a>, <a href=\"#row-002\">002</a>"));
    }

    #[test]
    fn intent_is_escaped() {
        let b = body(&rows());
        assert!(b.contains("two &lt;b&gt;bold&lt;/b&gt;"));
        assert!(!b.contains("<b>"));
    }
}
