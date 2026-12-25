//! Deterministic SVG diagrams with a text list of the same content.
//! Integers only, no random ids, no layout library: the same input gives the same bytes.

use crate::html::escape;
use std::collections::BTreeMap;

const BOX_W: i32 = 180;
const BOX_H: i32 = 64;
const GAP_X: i32 = 40;
const GAP_Y: i32 = 56;
const MARGIN: i32 = 20;
const KIND_ORDER: [&str; 5] = ["person", "system", "external", "container", "component"];

/// Whether a part exists today or is only planned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Built,
    Planned,
}

pub(crate) struct NodeBox {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub href: Option<String>,
    pub state: Option<State>,
}

pub(crate) struct Arrow {
    pub from: String,
    pub to: String,
    pub label: String,
}

/// The visible text of a state.
pub(crate) fn state_label(state: State) -> &'static str {
    match state {
        State::Built => "built",
        State::Planned => "planned",
    }
}

fn kind_rank(kind: &str) -> usize {
    KIND_ORDER
        .iter()
        .position(|k| *k == kind)
        .unwrap_or(KIND_ORDER.len())
}

/// Top-left corner of each box id: rows by kind, then by id.
fn layout(boxes: &[NodeBox]) -> (BTreeMap<&str, (i32, i32)>, i32, i32) {
    let mut sorted: Vec<&NodeBox> = boxes.iter().collect();
    sorted.sort_by(|a, b| {
        (kind_rank(&a.kind), &a.kind, &a.id).cmp(&(kind_rank(&b.kind), &b.kind, &b.id))
    });
    let mut pos = BTreeMap::new();
    let (mut row, mut cols, mut max_cols) = (-1i32, 0i32, 0i32);
    let mut last_kind: Option<&str> = None;
    for b in sorted {
        if last_kind != Some(b.kind.as_str()) {
            row += 1;
            cols = 0;
            last_kind = Some(b.kind.as_str());
        }
        let x = MARGIN + cols * (BOX_W + GAP_X);
        let y = MARGIN + row * (BOX_H + GAP_Y);
        pos.entry(b.id.as_str()).or_insert((x, y));
        cols += 1;
        max_cols = max_cols.max(cols);
    }
    let width = 2 * MARGIN + max_cols.max(1) * BOX_W + (max_cols - 1).max(0) * GAP_X;
    let height = 2 * MARGIN + (row + 1).max(1) * BOX_H + row.max(0) * GAP_Y;
    (pos, width, height)
}

fn box_svg(b: &NodeBox, x: i32, y: i32) -> String {
    let dash = if b.state == Some(State::Planned) {
        " stroke-dasharray=\"6 4\""
    } else {
        ""
    };
    let tx = x + BOX_W / 2;
    let mut s = format!(
        "<rect x=\"{x}\" y=\"{y}\" width=\"{BOX_W}\" height=\"{BOX_H}\" rx=\"6\" fill=\"#fff\" stroke=\"#222\" stroke-width=\"2\"{dash}/>\
<text x=\"{tx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"14\" fill=\"#111\">{}</text>",
        y + 26,
        escape(&b.label)
    );
    if let Some(st) = b.state {
        s.push_str(&format!(
            "<text x=\"{tx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"12\" fill=\"#444\">{}</text>",
            y + 46,
            state_label(st)
        ));
    }
    match &b.href {
        Some(h) => format!("<a href=\"{}\">{s}</a>", escape(h)),
        None => format!("<g>{s}</g>"),
    }
}

fn arrow_svg(a: &Arrow, pos: &BTreeMap<&str, (i32, i32)>, marker: &str) -> String {
    let (Some(f), Some(t)) = (pos.get(a.from.as_str()), pos.get(a.to.as_str())) else {
        return String::new();
    };
    let (x1, y1) = (f.0 + BOX_W / 2, f.1 + BOX_H / 2);
    let (x2, y2) = (t.0 + BOX_W / 2, t.1 + BOX_H / 2);
    let (mx, my) = ((x1 + x2) / 2, (y1 + y2) / 2 - 4);
    format!(
        "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"#555\" stroke-width=\"1\" marker-end=\"url(#{marker})\"/>\
<text x=\"{mx}\" y=\"{my}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#333\">{}</text>",
        escape(&a.label)
    )
}

fn text_list(boxes: &[NodeBox], arrows: &[Arrow]) -> String {
    let mut s = String::from("<ul>");
    for b in boxes {
        s.push_str(&format!("<li>{}", escape(&b.label)));
        if let Some(st) = b.state {
            s.push_str(&format!(" ({})", state_label(st)));
        }
        s.push_str("</li>");
    }
    for a in arrows {
        s.push_str(&format!(
            "<li>{} -&gt; {}: {}</li>",
            escape(&a.from),
            escape(&a.to),
            escape(&a.label)
        ));
    }
    s.push_str("</ul>");
    s
}

/// An inline SVG diagram followed by a text list of every element and arrow.
pub(crate) fn diagram(view_id: &str, title: &str, boxes: &[NodeBox], arrows: &[Arrow]) -> String {
    let (pos, w, h) = layout(boxes);
    let marker = format!("arrowhead-{}", escape(view_id));
    let mut s = format!(
        "<svg role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">\
<title>{}</title><defs><marker id=\"{marker}\" markerWidth=\"10\" markerHeight=\"8\" refX=\"9\" refY=\"4\" orient=\"auto\">\
<path d=\"M0,0 L10,4 L0,8 z\" fill=\"#555\"/></marker></defs>",
        escape(title)
    );
    for a in arrows {
        s.push_str(&arrow_svg(a, &pos, &marker));
    }
    for b in boxes {
        if let Some(&(x, y)) = pos.get(b.id.as_str()) {
            s.push_str(&box_svg(b, x, y));
        }
    }
    s.push_str("</svg>");
    s.push_str(&text_list(boxes, arrows));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nb(id: &str, label: &str, kind: &str, state: Option<State>, href: Option<&str>) -> NodeBox {
        NodeBox {
            id: id.into(),
            label: label.into(),
            kind: kind.into(),
            href: href.map(String::from),
            state,
        }
    }

    fn sample() -> (Vec<NodeBox>, Vec<Arrow>) {
        (
            vec![
                nb("b", "Beta", "container", Some(State::Planned), None),
                nb("a", "Alpha", "system", Some(State::Built), Some("a.html")),
                nb("c", "Gamma", "container", None, None),
            ],
            vec![Arrow {
                from: "a".into(),
                to: "b".into(),
                label: "calls".into(),
            }],
        )
    }

    #[test]
    fn nfr04_marker_id_per_view() {
        let (b, a) = sample();
        let one = diagram("one", "T", &b, &a);
        let two = diagram("two", "T", &b, &a);
        assert!(one.contains("<marker id=\"arrowhead-one\""));
        assert!(two.contains("<marker id=\"arrowhead-two\""));
        assert!(one.contains("marker-end=\"url(#arrowhead-one)\""));
        assert!(!one.contains("arrowhead-two"));
        assert!(two.contains("marker-end=\"url(#arrowhead-two)\""));
        assert!(!two.contains("arrowhead-one"));
    }

    #[test]
    fn same_input_same_bytes() {
        let (b, a) = sample();
        assert_eq!(diagram("v", "T", &b, &a), diagram("v", "T", &b, &a));
    }

    #[test]
    fn title_role_and_link() {
        let (b, a) = sample();
        let s = diagram("v", "My title", &b, &a);
        assert!(s.contains("<svg role=\"img\""));
        assert!(s.contains("<title>My title</title>"));
        assert!(s.contains("<a href=\"a.html\">"));
        assert!(s.contains("marker-end"));
    }

    #[test]
    fn planned_dashed_and_text_built_labelled() {
        // AC-10, AC-11
        let (b, a) = sample();
        let s = diagram("v", "T", &b, &a);
        assert_eq!(s.matches("stroke-dasharray").count(), 1);
        assert!(s.contains(">planned</text>"));
        assert!(s.contains(">built</text>"));
        let only = diagram("v", "T", &[nb("x", "X", "system", None, None)], &[]);
        assert!(!only.contains("planned") && !only.contains("built"));
    }

    #[test]
    fn text_list_holds_all() {
        let (b, a) = sample();
        let s = diagram("v", "T", &b, &a);
        let list = &s[s.find("</svg>").unwrap()..];
        for t in [
            "Alpha (built)",
            "Beta (planned)",
            "<li>Gamma</li>",
            "a -&gt; b: calls",
        ] {
            assert!(list.contains(t), "{t}");
        }
    }

    #[test]
    fn escapes_labels() {
        let s = diagram(
            "v",
            "a<b",
            &[nb("x", "<script>", "system", None, None)],
            &[],
        );
        assert!(!s.contains("<script>"));
        assert!(s.contains("&lt;script&gt;") && s.contains("<title>a&lt;b</title>"));
    }

    #[test]
    fn rows_by_kind_then_id() {
        let (b, _) = sample();
        let (pos, _, _) = layout(&b);
        assert!(pos["a"].1 < pos["b"].1);
        assert_eq!(pos["b"].1, pos["c"].1);
        assert!(pos["b"].0 < pos["c"].0);
    }
}
