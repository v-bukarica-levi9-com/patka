//! Deterministic SVG diagrams with a text list of the same content.
//! Integers only, no random ids, no layout library: the same input gives the same bytes.

use crate::html::escape;
use std::collections::BTreeMap;

const BOX_W: i32 = 200;
const BOX_H: i32 = 64;
const GAP_X: i32 = 40;
const MARGIN: i32 = 20;
/// Space between rows: with labels on the arrows, and without.
const GAP_LABELLED: i32 = 112;
const GAP_PLAIN: i32 = 72;
/// Characters on one line of a box name or an arrow label.
const WRAP: usize = 26;
/// The label every arrow of the component view has; it is said once, not on each arrow.
const MAY_USE: &str = "may use";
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

/// Words of `text` on lines of at most `WRAP` characters (a longer word keeps its own line).
fn wrap(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= WRAP => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// The arrows to draw, as box indexes. In the "may use" view a use that a chain of
/// other arrows already shows is not drawn (the text list still has it).
fn drawn(boxes: &[NodeBox], arrows: &[Arrow]) -> Vec<(usize, usize, String)> {
    let index: BTreeMap<&str, usize> = boxes
        .iter()
        .enumerate()
        .map(|(i, b)| (b.id.as_str(), i))
        .collect();
    let all: Vec<(usize, usize, String)> = arrows
        .iter()
        .filter_map(|a| {
            let f = *index.get(a.from.as_str())?;
            let t = *index.get(a.to.as_str())?;
            Some((f, t, a.label.clone()))
        })
        .collect();
    if !all.iter().all(|a| a.2 == MAY_USE) {
        return all;
    }
    all.iter()
        .filter(|(f, t, _)| {
            !all.iter()
                .any(|(f2, mid, _)| f2 == f && mid != t && reaches(&all, *mid, *t, boxes.len()))
        })
        .map(|(f, t, _)| (*f, *t, String::new()))
        .collect()
}

fn reaches(arrows: &[(usize, usize, String)], from: usize, to: usize, depth: usize) -> bool {
    depth > 0
        && arrows
            .iter()
            .any(|(f, t, _)| *f == from && (*t == to || reaches(arrows, *t, to, depth - 1)))
}

struct Layout {
    /// Top-left corner of each box.
    pos: Vec<(i32, i32)>,
    /// For each drawn arrow, the column (left x) it takes in every row it passes through.
    via: Vec<Vec<(i32, i32)>>,
    width: i32,
    height: i32,
}

/// Rows follow the arrows (a user is above what it uses); ties are ordered by kind, then id.
/// An arrow that skips a row gets an empty column there, so it never crosses a box.
fn layout(boxes: &[NodeBox], arrows: &[(usize, usize, String)], gap_y: i32) -> Layout {
    let n = boxes.len();
    let mut rank = vec![0usize; n];
    for _ in 0..n {
        for (f, t, _) in arrows {
            if f != t && rank[*t] <= rank[*f] && rank[*f] + 1 < n {
                rank[*t] = rank[*f] + 1;
            }
        }
    }
    let rows_n = rank.iter().max().map_or(1, |r| r + 1);
    // Items: the boxes, then one stand-in per row an arrow passes through.
    let mut row_of = rank.clone();
    let mut chains: Vec<Vec<usize>> = Vec::new();
    for (f, t, _) in arrows {
        let mut chain = vec![*f];
        for r in rank[*f] + 1..rank[*t] {
            chain.push(row_of.len());
            row_of.push(r);
        }
        chain.push(*t);
        chains.push(chain);
    }
    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); rows_n];
    let mut order: Vec<usize> = (0..row_of.len()).collect();
    order.sort_by_key(|&i| {
        boxes.get(i).map_or((KIND_ORDER.len() + 1, "", "", i), |b| {
            (kind_rank(&b.kind), b.kind.as_str(), b.id.as_str(), i)
        })
    });
    for i in order {
        rows[row_of[i]].push(i);
    }
    // Fewer crossings: move each item under the middle of its neighbours.
    let mut slot = vec![0usize; row_of.len()];
    for pass in 0..4 {
        for row in &rows {
            for (k, &i) in row.iter().enumerate() {
                slot[i] = k;
            }
        }
        for step in 1..rows_n {
            let r = if pass % 2 == 0 {
                step
            } else {
                rows_n - 1 - step
            };
            let near = if pass % 2 == 0 { r - 1 } else { r + 1 };
            let key = |i: usize| {
                let (mut sum, mut count) = (0usize, 0usize);
                for c in &chains {
                    for w in c.windows(2) {
                        for (a, b) in [(w[0], w[1]), (w[1], w[0])] {
                            if a == i && row_of[b] == near {
                                sum += slot[b];
                                count += 1;
                            }
                        }
                    }
                }
                (sum * 100).checked_div(count).unwrap_or(slot[i] * 100)
            };
            let mut row = rows[r].clone();
            row.sort_by_key(|&i| key(i));
            for (k, &i) in row.iter().enumerate() {
                slot[i] = k;
            }
            rows[r] = row;
        }
    }
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0).max(1) as i32;
    let step_x = BOX_W + GAP_X;
    let mut at = vec![(0, 0); row_of.len()];
    for (r, row) in rows.iter().enumerate() {
        let left = MARGIN + (cols - row.len() as i32) * step_x / 2;
        for (k, &i) in row.iter().enumerate() {
            at[i] = (
                left + k as i32 * step_x,
                MARGIN + r as i32 * (BOX_H + gap_y),
            );
        }
    }
    Layout {
        via: chains
            .iter()
            .map(|c| c[1..c.len() - 1].iter().map(|&i| at[i]).collect())
            .collect(),
        pos: at[..n].to_vec(),
        width: 2 * MARGIN + cols * BOX_W + (cols - 1) * GAP_X,
        height: 2 * MARGIN + rows_n as i32 * BOX_H + (rows_n as i32 - 1) * gap_y,
    }
}

fn box_svg(b: &NodeBox, x: i32, y: i32) -> String {
    let dash = if b.state == Some(State::Planned) {
        " stroke-dasharray=\"6 4\""
    } else {
        ""
    };
    let fill = if b.state == Some(State::Built) {
        "#e8f4ea"
    } else {
        "#fff"
    };
    let tx = x + BOX_W / 2;
    let mut s = format!(
        "<rect x=\"{x}\" y=\"{y}\" width=\"{BOX_W}\" height=\"{BOX_H}\" rx=\"6\" fill=\"{fill}\" stroke=\"#222\" stroke-width=\"2\"{dash}/>"
    );
    let name = wrap(&b.label);
    let lines = name.len() as i32 + i32::from(b.state.is_some());
    let mut ty = y + BOX_H / 2 - lines * 9 + 14;
    for l in &name {
        s.push_str(&format!(
            "<text x=\"{tx}\" y=\"{ty}\" text-anchor=\"middle\" font-size=\"14\" fill=\"#111\">{}</text>",
            escape(l)
        ));
        ty += 18;
    }
    if let Some(st) = b.state {
        s.push_str(&format!(
            "<text x=\"{tx}\" y=\"{ty}\" text-anchor=\"middle\" font-size=\"12\" fill=\"#444\">{}</text>",
            state_label(st)
        ));
    }
    match &b.href {
        Some(h) => format!("<a href=\"{}\">{s}</a>", escape(h)),
        None => format!("<g>{s}</g>"),
    }
}

/// The line of one arrow and, apart from it, its label (drawn later, on top of all lines).
fn arrow_svg(
    (from, to, label): &(usize, usize, String),
    l: &Layout,
    via: &[(i32, i32)],
    arrows: &[(usize, usize, String)],
    marker: &str,
) -> (String, String) {
    let (f, t) = (l.pos[*from], l.pos[*to]);
    let down = t.1 > f.1;
    let start = (f.0 + BOX_W / 2, if down { f.1 + BOX_H } else { f.1 });
    let end = (t.0 + BOX_W / 2, if down { t.1 } else { t.1 + BOX_H });
    let mut points = vec![start];
    let mut text = String::new();
    if label.is_empty() || !down {
        for v in via {
            points.push((v.0 + BOX_W / 2, v.1));
            points.push((v.0 + BOX_W / 2, v.1 + BOX_H));
        }
        points.push(end);
    } else {
        // Right-angled, with the label next to the end that fewer arrows share, so labels stay apart.
        let outs = arrows.iter().filter(|a| a.0 == *from).count();
        let ins = arrows.iter().filter(|a| a.1 == *to).count();
        let near_source = outs <= ins;
        let lines = wrap(label);
        let (lx, ly);
        if near_source {
            let next = via
                .first()
                .map_or((end.0, end.1), |v| (v.0 + BOX_W / 2, v.1));
            let bus = next.1 - 18;
            points.extend([(start.0, bus), (next.0, bus)]);
            (lx, ly) = (start.0, (start.1 + bus) / 2);
            if let Some(v) = via.last() {
                points.push((next.0, v.1 + BOX_H));
                points.push((next.0, end.1 - 18));
                points.push((end.0, end.1 - 18));
            }
        } else {
            let prev = via.last().map_or(start, |v| (v.0 + BOX_W / 2, v.1 + BOX_H));
            if !via.is_empty() {
                let first = via[0].0 + BOX_W / 2;
                points.push((start.0, start.1 + 18));
                points.push((first, start.1 + 18));
            }
            let bus = prev.1 + 18;
            points.extend([(prev.0, bus), (end.0, bus)]);
            (lx, ly) = (end.0, (bus + end.1) / 2);
        }
        points.push(end);
        let half = lines.iter().map(|x| x.chars().count()).max().unwrap_or(0) as i32 * 3 + 4;
        let top = ly - lines.len() as i32 * 7 - 2;
        text = format!(
            "<rect x=\"{}\" y=\"{top}\" width=\"{}\" height=\"{}\" fill=\"#fff\"/>",
            lx - half,
            2 * half,
            lines.len() as i32 * 14 + 4
        );
        for (k, line) in lines.iter().enumerate() {
            text.push_str(&format!(
                "<text x=\"{lx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#333\">{}</text>",
                top + 13 + k as i32 * 14,
                escape(line)
            ));
        }
    }
    let path: Vec<String> = points.iter().map(|(x, y)| format!("{x},{y}")).collect();
    (
        format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"#555\" stroke-width=\"1\" marker-end=\"url(#{marker})\"/>",
            path.join(" ")
        ),
        text,
    )
}

fn text_list(boxes: &[NodeBox], arrows: &[Arrow]) -> String {
    let mut s = String::from("<ul>");
    for b in boxes {
        s.push_str(&format!("<li>{}", escape(&b.label)));
        if let Some(st) = b.state {
            s.push_str(&format!(" ({})", state_label(st)));
        }
        let uses: Vec<String> = arrows
            .iter()
            .filter(|a| a.label == MAY_USE && a.from == b.id)
            .map(|a| escape(&a.to))
            .collect();
        if !uses.is_empty() {
            s.push_str(&format!(": may use {}", uses.join(", ")));
        }
        s.push_str("</li>");
    }
    let name = |id: &str| {
        boxes
            .iter()
            .find(|b| b.id == id)
            .map_or_else(|| escape(id), |b| escape(&b.label))
    };
    for a in arrows.iter().filter(|a| a.label != MAY_USE) {
        s.push_str(&format!(
            "<li>{} -&gt; {}: {}</li>",
            name(&a.from),
            name(&a.to),
            escape(&a.label)
        ));
    }
    s.push_str("</ul>");
    s
}

/// An inline SVG diagram followed by a text list of every element and arrow.
pub(crate) fn diagram(view_id: &str, title: &str, boxes: &[NodeBox], arrows: &[Arrow]) -> String {
    let lines = drawn(boxes, arrows);
    let labelled = lines.iter().any(|a| !a.2.is_empty());
    let l = layout(
        boxes,
        &lines,
        if labelled { GAP_LABELLED } else { GAP_PLAIN },
    );
    let (w, h) = (l.width, l.height);
    let marker = format!("arrowhead-{}", escape(view_id));
    let mut s = format!(
        "<svg role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">\
<title>{}</title><defs><marker id=\"{marker}\" markerWidth=\"10\" markerHeight=\"8\" refX=\"9\" refY=\"4\" orient=\"auto\">\
<path d=\"M0,0 L10,4 L0,8 z\" fill=\"#555\"/></marker></defs>",
        escape(title)
    );
    let mut labels = String::new();
    for (a, via) in lines.iter().zip(&l.via) {
        let (line, text) = arrow_svg(a, &l, via, &lines, &marker);
        s.push_str(&line);
        labels.push_str(&text);
    }
    s.push_str(&labels);
    for (b, &(x, y)) in boxes.iter().zip(&l.pos) {
        s.push_str(&box_svg(b, x, y));
    }
    s.push_str("</svg>");
    s.push_str(&text_list(boxes, arrows));
    if arrows.iter().any(|a| a.label == MAY_USE) {
        s.push_str("<p>An arrow means may use. A use that a chain of arrows already shows is not drawn; the list has every one.</p>");
    }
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
            "Alpha -&gt; Beta: calls",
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
    fn rows_follow_arrows_and_skip_no_box() {
        let (b, _) = sample();
        let l = layout(&b, &[(1, 0, String::new())], GAP_PLAIN);
        assert!(l.pos[1].1 < l.pos[0].1);
        assert_eq!(l.pos[1].1, l.pos[2].1);
        let skip = [
            (1, 2, String::new()),
            (2, 0, String::new()),
            (1, 0, String::new()),
        ];
        let l = layout(&b, &skip, GAP_PLAIN);
        assert_eq!(l.via[2].len(), 1);
        assert_ne!(l.via[2][0], l.pos[2]);
    }

    #[test]
    fn may_use_draws_no_implied_arrow() {
        let (b, _) = sample();
        let use_of = |f: &str, t: &str| Arrow {
            from: f.into(),
            to: t.into(),
            label: MAY_USE.into(),
        };
        let a = [use_of("a", "c"), use_of("c", "b"), use_of("a", "b")];
        assert_eq!(drawn(&b, &a).len(), 2);
        let s = diagram("v", "T", &b, &a);
        assert!(s.contains("Alpha (built): may use c, b"));
    }
}
