//! The Architecture page (AC-09, AC-10, AC-11, SITE-05).

use std::fmt::Write as _;

use crate::html::{escape, page};
use crate::model::{Element, ElementKind, View, ViewKind};
use crate::svg::{self, Arrow, NodeBox, State};
use crate::{Context, Errors, Output, state};

/// The label of an arrow of the component view (A-06).
const MAY_USE: &str = "may use";

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(
        out,
        errs,
        "architecture.html",
        page(0, "Architecture", &body(ctx)),
    );
}

fn body(ctx: &Context) -> String {
    let mut html = String::new();
    for kind in [ViewKind::Context, ViewKind::Container, ViewKind::Component] {
        for v in ctx.model.view.iter().filter(|v| v.kind == kind) {
            view_section(&mut html, ctx, v);
        }
    }
    html.push_str("<section><h2>Elements</h2>");
    for e in &ctx.model.element {
        entry(&mut html, ctx, e);
    }
    html.push_str("</section>");
    html
}

fn kind_text(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Person => "person",
        ElementKind::System => "system",
        ElementKind::External => "external",
        ElementKind::Container => "container",
        ElementKind::Component => "component",
    }
}

fn element_state(ctx: &Context, e: &Element) -> Option<State> {
    state::of(
        e.kind,
        &e.rows,
        e.path.as_deref(),
        &ctx.repo_root,
        &ctx.rows,
    )
}

fn view_section(html: &mut String, ctx: &Context, v: &View) {
    let boxes = view_boxes(ctx, v);
    let arrows = view_arrows(ctx, v);
    let _ = write!(
        html,
        "<section id=\"view-{}\"><h2>{}</h2>{}</section>",
        escape(&v.id),
        escape(&v.title),
        svg::diagram(&v.id, &v.title, &boxes, &arrows)
    );
}

fn view_boxes(ctx: &Context, v: &View) -> Vec<NodeBox> {
    v.elements
        .iter()
        .filter_map(|id| ctx.model.element.iter().find(|e| &e.id == id))
        .map(|e| NodeBox {
            id: e.id.clone(),
            label: e.name.clone(),
            kind: kind_text(e.kind).to_string(),
            href: Some(box_href(ctx, e)),
            state: element_state(ctx, e),
        })
        .collect()
}

/// A container that is the parent of a component view links to that view.
fn box_href(ctx: &Context, e: &Element) -> String {
    let drill = ctx.model.view.iter().find(|v| {
        v.kind == ViewKind::Component
            && v.elements.iter().any(|id| {
                ctx.model
                    .element
                    .iter()
                    .any(|c| &c.id == id && c.parent.as_deref() == Some(e.id.as_str()))
            })
    });
    match drill {
        Some(v) if e.kind == ElementKind::Container => format!("#view-{}", v.id),
        _ => format!("#el-{}", e.id),
    }
}

fn view_arrows(ctx: &Context, v: &View) -> Vec<Arrow> {
    let inside = |id: &str| v.elements.iter().any(|x| x == id);
    if v.kind == ViewKind::Component {
        return ctx
            .arrows
            .iter()
            .filter(|(f, t)| inside(f) && inside(t))
            .map(|(f, t)| Arrow {
                from: f.clone(),
                to: t.clone(),
                label: MAY_USE.to_string(),
            })
            .collect();
    }
    ctx.model
        .relationship
        .iter()
        .filter(|r| inside(&r.from) && inside(&r.to))
        .map(|r| Arrow {
            from: r.from.clone(),
            to: r.to.clone(),
            label: r.label.clone(),
        })
        .collect()
}

fn entry(html: &mut String, ctx: &Context, e: &Element) {
    let _ = write!(
        html,
        "<article id=\"el-{}\"><h3>{}</h3><p>{}</p>",
        escape(&e.id),
        escape(&e.name),
        escape(&e.description)
    );
    match &e.path {
        Some(p) => {
            let _ = write!(html, "<p>Path: <code>{}</code></p>", escape(p));
        }
        None => html.push_str("<p>Path: none yet</p>"),
    }
    if !e.rows.is_empty() {
        html.push_str("<p>Built by roadmap rows:");
        for r in &e.rows {
            let _ = write!(
                html,
                " <a href=\"progress.html#row-{0}\">{0}</a>",
                escape(r)
            );
        }
        html.push_str("</p>");
    }
    if let Some(st) = element_state(ctx, e) {
        let _ = write!(html, "<p>State: {}</p>", svg::state_label(st));
    }
    html.push_str("</article>");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::tests::ctx;

    fn real() -> Context {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut errs = Errors::default();
        let m = crate::model::load(&root, &mut errs).unwrap();
        let rows = crate::roadmap::load(&root, &m.progress, &mut errs);
        let md = std::fs::read_to_string(root.join("architecture.md")).unwrap();
        let (_, arrows) = crate::layers::parse(&md);
        let mut c = ctx(&root, &[]);
        c.model = m;
        c.rows = rows;
        c.arrows = arrows;
        c
    }

    fn components(c: &Context) -> (Vec<NodeBox>, Vec<Arrow>) {
        let v = c.model.view.iter().find(|v| v.id == "components").unwrap();
        (view_boxes(c, v), view_arrows(c, v))
    }

    fn has(arrows: &[Arrow], f: &str, t: &str) -> bool {
        arrows.iter().any(|a| a.from == f && a.to == t)
    }

    /// AC-09: one box per crate row, arrows from the layer rules.
    #[test]
    fn ac09_component_view_boxes_and_arrows() {
        let c = real();
        let (boxes, arrows) = components(&c);
        assert_eq!(boxes.len(), 14);
        assert_eq!(
            boxes.len(),
            crate::layers::parse(
                &std::fs::read_to_string(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../architecture.md")
                )
                .unwrap()
            )
            .0
            .len()
        );
        assert!(has(&arrows, "codegen", "validate"));
        assert!(!has(&arrows, "codegen", "interp"));
        assert_eq!(arrows.iter().filter(|a| a.from == "cli").count(), 10);
        assert_eq!(arrows.iter().filter(|a| a.from == "site").count(), 0);
        assert!(arrows.iter().all(|a| a.label == MAY_USE));
    }

    /// AC-11: built and planned labels.
    #[test]
    fn ac11_states() {
        let c = real();
        let (boxes, _) = components(&c);
        let st = |id: &str| boxes.iter().find(|b| b.id == id).unwrap().state;
        for id in ["validate", "wasm", "app"] {
            assert_eq!(st(id), Some(State::Planned), "{id}");
        }
        assert_eq!(st("cli"), Some(State::Built));
        assert_eq!(st("site"), Some(State::Built));
        let html = body(&c);
        assert!(html.contains(">planned</text>") && html.contains(">built</text>"));
        let cont = c.model.view.iter().find(|v| v.id == "containers").unwrap();
        let ide = view_boxes(&c, cont)
            .into_iter()
            .find(|b| b.id == "ide")
            .unwrap();
        assert_eq!(ide.state, Some(State::Planned));
    }

    /// AC-10: every box links to an entry or view that exists; the workspace drills down.
    #[test]
    fn ac10_links_resolve() {
        let c = real();
        let html = body(&c);
        let mut n = 0;
        for part in html.split("<a href=\"#").skip(1) {
            let target = &part[..part.find('"').unwrap()];
            let id = if let Some(v) = target.strip_prefix("view-") {
                format!("id=\"view-{v}\"")
            } else {
                format!("id=\"{target}\"")
            };
            assert!(html.contains(&id), "{target}");
            n += 1;
        }
        assert!(n > 14);
        assert!(html.contains("<a href=\"#view-components\">"));
        assert!(html.contains("href=\"progress.html#row-"));
        assert!(html.contains("none yet"));
    }

    /// NFR-04: each SVG has a title and a text list.
    #[test]
    fn nfr04_title_and_list_per_svg() {
        let html = body(&real());
        assert_eq!(html.matches("<svg").count(), 3);
        assert_eq!(html.matches("</svg><ul>").count(), 3);
        assert_eq!(html.matches("</title>").count(), 3);
    }

    #[test]
    fn context_and_container_arrows_come_from_relationships() {
        let c = real();
        let v = c.model.view.iter().find(|v| v.id == "context").unwrap();
        let arrows = view_arrows(&c, v);
        assert!(!arrows.is_empty());
        assert!(arrows.iter().all(|a| a.label != MAY_USE));
    }
}
