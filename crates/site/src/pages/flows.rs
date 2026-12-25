//! The Flows page (AC-12, AC-11, SITE-07).

use std::fmt::Write as _;

use crate::html::{escape, page};
use crate::model::{ElementKind, Flow, Step};
use crate::{Context, Errors, Output};

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(out, errs, "flows.html", page(0, "Flows", &body(ctx)));
}

fn body(ctx: &Context) -> String {
    let mut html = String::new();
    for flow in &ctx.model.flow {
        section(&mut html, ctx, flow);
    }
    html
}

fn section(html: &mut String, ctx: &Context, flow: &Flow) {
    let _ = write!(html, "<section><h2>{}</h2><ol>", escape(&flow.title));
    for step in &flow.step {
        item(html, ctx, step);
    }
    html.push_str("</ol></section>");
}

fn item(html: &mut String, ctx: &Context, step: &Step) {
    let state = crate::state::of(
        ElementKind::Component,
        &step.rows,
        None,
        &ctx.repo_root,
        &ctx.rows,
    )
    .map(crate::svg::state_label)
    .unwrap_or("planned");
    let rows: Vec<String> = step
        .rows
        .iter()
        .map(|r| {
            format!(
                "<a href=\"progress.html#row-{id}\">{id}</a>",
                id = escape(r)
            )
        })
        .collect();
    let _ = write!(
        html,
        "<li id=\"step-{name}\"><strong>{name}</strong>: {text} \
Runs in <a href=\"architecture.html#el-{el}\">{el}</a>. Roadmap rows: {rows}. State: {state}.</li>",
        name = escape(&step.name),
        text = escape(&step.text),
        el = escape(&step.element),
        rows = rows.join(", "),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::tests::{ctx, fixture};

    fn step(name: &str, text: &str, element: &str) -> Step {
        Step {
            name: name.into(),
            element: element.into(),
            text: text.into(),
            rows: vec!["001".into()],
        }
    }

    /// AC-12, AC-11: the real pipeline flow, in order, all planned today.
    #[test]
    fn ac12_ac11_real_pipeline_steps() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut errs = Errors::default();
        let m = crate::model::load(&root, &mut errs).unwrap();
        let mut c = ctx(&root, &[]);
        c.rows = crate::roadmap::load(&root, &m.progress, &mut errs);
        c.model.flow = m.flow;
        let html = body(&c);
        assert_eq!(errs.len(), 0);
        let names = [
            "prompt",
            "graph",
            "validate",
            "interpret",
            "compile",
            "verify",
            "evidence",
        ];
        let mut at = 0;
        for n in names {
            let p = html[at..].find(&format!("<li id=\"step-{n}\">")).unwrap();
            at += p + 1;
        }
        assert_eq!(html.matches("architecture.html#el-").count(), 7);
        assert_eq!(html.matches("State: planned.").count(), 7);
        assert!(!html.contains("State: built."));
    }

    /// AC-12: text is escaped and a built row shows built.
    #[test]
    fn ac12_escapes_and_shows_built() {
        let dir = fixture("flows", &[]);
        let mut c = ctx(&dir, &[]);
        c.model.flow = vec![Flow {
            id: "f".into(),
            title: "<T>".into(),
            step: vec![step("a<b", "x & <y>", "el\"1")],
        }];
        c.rows = vec![crate::roadmap::Row {
            id: "001".into(),
            feature: "f".into(),
            intent: String::new(),
            depends_on: vec![],
            acs: vec![],
            file: String::new(),
            built: true,
        }];
        let html = body(&c);
        assert!(html.contains("&lt;T&gt;") && html.contains("x &amp; &lt;y&gt;"));
        assert!(!html.contains("<y>") && !html.contains("el\"1"));
        assert!(html.contains("progress.html#row-001") && html.contains("State: built."));
    }
}
