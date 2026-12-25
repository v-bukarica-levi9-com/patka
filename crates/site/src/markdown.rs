//! The Markdown reader for the document pages: a small subset (A-04), safe by construction (THR-01).
//! Everything that is not understood is shown as escaped text, never as an error.

use crate::html::escape;

/// What the caller makes of a relative link target.
pub(crate) enum Link {
    Href(String),
    Text,
}

type Resolve<'a> = dyn FnMut(&str, usize) -> Link + 'a;

/// The text of the first `# ` line outside code blocks.
pub(crate) fn first_h1(body: &str) -> Option<String> {
    lines_outside_code(body)
        .into_iter()
        .find_map(|(_, line, code)| match heading_of(line) {
            Some((1, text)) if !code => Some(text.to_string()),
            _ => None,
        })
}

/// Each line with its 1-based line number and whether it is inside a fenced code block (the fence
/// lines count as code). A block opened by ``` closes only on ```, one opened by ~~~ only on ~~~.
pub(crate) fn lines_outside_code(text: &str) -> Vec<(usize, &str, bool)> {
    let mut open: Option<char> = None;
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let was_open = open.is_some();
            if let Some(f) = fence_of(line) {
                open = match open {
                    None => Some(f),
                    Some(o) if o == f => None,
                    other => other,
                };
                return (i + 1, line, true);
            }
            (i + 1, line, was_open)
        })
        .collect()
}

/// The anchor id of a heading: lowercase letters and digits, spaces and `-` become `-`.
pub(crate) fn slug(heading: &str) -> String {
    heading
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-'))
        .map(|c| if c == ' ' { '-' } else { c })
        .flat_map(char::to_lowercase)
        .collect()
}

/// Renders `body` as HTML. `first_line` is the file line of the body's first line.
/// `resolve` gets each relative link target (with any `#anchor`) and its file line.
pub(crate) fn render(body: &str, first_line: usize, resolve: &mut Resolve) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let no = first_line + i;
        if line.trim().is_empty() {
            i += 1;
        } else if let Some(f) = fence_of(line) {
            i = code_block(&lines, i, f, &mut out);
        } else if let Some((level, text)) = heading_of(line) {
            out.push_str(&format!(
                "<h{level} id=\"{}\">{}</h{level}>",
                escape(&slug(text)),
                inline(text, no, resolve)
            ));
            i += 1;
        } else if is_table_start(&lines, i) {
            i = table(&lines, i, first_line, &mut out, resolve);
        } else if list_item(line).is_some() {
            i = list(&lines, i, first_line, &mut out, resolve);
        } else {
            i = paragraph(&lines, i, first_line, &mut out, resolve);
        }
    }
    out
}

fn fence_of(line: &str) -> Option<char> {
    let t = line.trim_start();
    if t.starts_with("```") {
        Some('`')
    } else if t.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

pub(crate) fn heading_of(line: &str) -> Option<(usize, &str)> {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &line[hashes..];
    if !rest.starts_with(' ') {
        return None;
    }
    Some((hashes, rest.trim().trim_end_matches('#').trim_end()))
}

fn code_block(lines: &[&str], start: usize, f: char, out: &mut String) -> usize {
    let mut i = start + 1;
    let mut code = String::new();
    while i < lines.len() && fence_of(lines[i]) != Some(f) {
        code.push_str(lines[i]);
        code.push('\n');
        i += 1;
    }
    out.push_str(&format!("<pre><code>{}</code></pre>", escape(&code)));
    i + 1
}

fn list_item(line: &str) -> Option<(usize, bool, &str)> {
    let t = line.trim_start();
    let indent = line.len() - t.len();
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        return Some((indent, false, rest.trim()));
    }
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if digits > 0
        && let Some(rest) = t[digits..].strip_prefix(". ")
    {
        return Some((indent, true, rest.trim()));
    }
    None
}

fn list(lines: &[&str], start: usize, first: usize, out: &mut String, r: &mut Resolve) -> usize {
    // Each item: indent, ordered, rendered text. An indented line after an item continues it.
    let mut items: Vec<(usize, bool, String)> = Vec::new();
    let mut end = start;
    while end < lines.len() {
        let (line, no) = (lines[end], first + end);
        if let Some((indent, ordered, text)) = list_item(line) {
            items.push((indent, ordered, inline(text, no, r)));
        } else if line.starts_with([' ', '\t'])
            && !line.trim().is_empty()
            && fence_of(line).is_none()
            && let Some(last) = items.last_mut()
        {
            last.2.push(' ');
            last.2.push_str(&inline(line.trim(), no, r));
        } else {
            break;
        }
        end += 1;
    }
    let base = items.iter().map(|(ind, _, _)| *ind).min().unwrap_or(0);
    let (mut open, mut item_open): (Vec<bool>, Vec<bool>) = (Vec::new(), Vec::new());
    for (indent, ordered, html) in items {
        // A list cannot start (or nest) deeper than one level below what is open.
        let level = usize::from(indent >= base + 2).min(open.len());
        while open.len() > level + 1 {
            close_list(&mut open, &mut item_open, out);
        }
        if open.len() == level + 1 && item_open[level] {
            out.push_str("</li>");
            item_open[level] = false;
        }
        if open.len() <= level {
            open.push(ordered);
            item_open.push(false);
            out.push_str(if ordered { "<ol>" } else { "<ul>" });
        }
        out.push_str("<li>");
        item_open[level] = true;
        out.push_str(&html);
    }
    while !open.is_empty() {
        close_list(&mut open, &mut item_open, out);
    }
    end
}

fn close_list(open: &mut Vec<bool>, item_open: &mut Vec<bool>, out: &mut String) {
    if item_open.pop() == Some(true) {
        out.push_str("</li>");
    }
    out.push_str(if open.pop() == Some(true) {
        "</ol>"
    } else {
        "</ul>"
    });
}

fn cells(line: &str) -> Vec<&str> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(str::trim).collect()
}

fn is_separator(line: &str) -> bool {
    line.contains('-')
        && line.contains('|')
        && cells(line).iter().all(|c| {
            !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')) && c.contains('-')
        })
}

fn is_table_start(lines: &[&str], i: usize) -> bool {
    lines[i].contains('|') && lines.get(i + 1).is_some_and(|l| is_separator(l))
}

fn row(cell: &str, line: &str, no: usize, out: &mut String, r: &mut Resolve) {
    out.push_str("<tr>");
    for c in cells(line) {
        out.push_str(&format!("<{cell}>{}</{cell}>", inline(c, no, r)));
    }
    out.push_str("</tr>");
}

fn table(lines: &[&str], start: usize, first: usize, out: &mut String, r: &mut Resolve) -> usize {
    out.push_str("<table><thead>");
    row("th", lines[start], first + start, out, r);
    out.push_str("</thead><tbody>");
    let mut i = start + 2;
    while i < lines.len() && !lines[i].trim().is_empty() && lines[i].contains('|') {
        row("td", lines[i], first + i, out, r);
        i += 1;
    }
    out.push_str("</tbody></table>");
    i
}

fn starts_block(lines: &[&str], i: usize) -> bool {
    let l = lines[i];
    l.trim().is_empty()
        || fence_of(l).is_some()
        || heading_of(l).is_some()
        || list_item(l).is_some()
        || is_table_start(lines, i)
}

fn paragraph(
    lines: &[&str],
    start: usize,
    first: usize,
    out: &mut String,
    r: &mut Resolve,
) -> usize {
    let mut i = start;
    let mut parts = Vec::new();
    while i < lines.len() && (i == start || !starts_block(lines, i)) {
        parts.push(inline(lines[i].trim(), first + i, r));
        i += 1;
    }
    out.push_str(&format!("<p>{}</p>", parts.join("\n")));
    i
}

fn inline(text: &str, line: usize, r: &mut Resolve) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let step = match c {
            '`' => code_span(&chars, i, &mut out),
            '*' | '_' => emphasis(&chars, i, line, r, &mut out),
            '[' => link(&chars, i, line, r, &mut out),
            _ => None,
        };
        match step {
            Some(next) => i = next,
            None => {
                out.push_str(&escape(&c.to_string()));
                i += 1;
            }
        }
    }
    out
}

fn find(chars: &[char], from: usize, pat: &[char]) -> Option<usize> {
    (from..chars.len().saturating_sub(pat.len() - 1)).find(|&k| chars[k..].starts_with(pat))
}

fn code_span(chars: &[char], i: usize, out: &mut String) -> Option<usize> {
    let end = find(chars, i + 1, &['`'])?;
    let code: String = chars[i + 1..end].iter().collect();
    out.push_str(&format!("<code>{}</code>", escape(&code)));
    Some(end + 1)
}

fn emphasis(
    chars: &[char],
    i: usize,
    line: usize,
    r: &mut Resolve,
    out: &mut String,
) -> Option<usize> {
    let c = chars[i];
    let strong = chars.get(i + 1) == Some(&c);
    let mark: Vec<char> = if strong { vec![c, c] } else { vec![c] };
    let open = i + mark.len();
    if c == '_' && i > 0 && chars[i - 1].is_alphanumeric() {
        return None;
    }
    if chars.get(open).is_none_or(|x| x.is_whitespace()) {
        return None;
    }
    let mut from = open;
    let end = loop {
        let k = find(chars, from, &mark)?;
        let closes = !chars[k - 1].is_whitespace()
            && (c != '_'
                || chars
                    .get(k + mark.len())
                    .is_none_or(|x| !x.is_alphanumeric()));
        if closes && k > open {
            break k;
        }
        from = k + 1;
    };
    let inner: String = chars[open..end].iter().collect();
    let tag = if strong { "strong" } else { "em" };
    out.push_str(&format!("<{tag}>{}</{tag}>", inline(&inner, line, r)));
    Some(end + mark.len())
}

fn link(chars: &[char], i: usize, line: usize, r: &mut Resolve, out: &mut String) -> Option<usize> {
    let close = find(chars, i + 1, &[']'])?;
    if chars.get(close + 1) != Some(&'(') {
        return None;
    }
    let mut depth = 0;
    let end = chars[close + 2..].iter().position(|&c| {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            ')' => return true,
            _ => {}
        }
        false
    })? + close
        + 2;
    let label: String = chars[i + 1..close].iter().collect();
    let target: String = chars[close + 2..end]
        .iter()
        .collect::<String>()
        .trim()
        .to_string();
    let shown = inline(&label, line, r);
    let lower = target.to_ascii_lowercase();
    let href = if ["http:", "https:", "mailto:"]
        .iter()
        .any(|s| lower.starts_with(s))
    {
        Some(target)
    } else if refused(&target) {
        None
    } else {
        match r(&target, line) {
            Link::Href(h) => Some(h),
            Link::Text => None,
        }
    };
    match href {
        Some(h) => out.push_str(&format!("<a href=\"{}\">{shown}</a>", escape(&h))),
        None => out.push_str(&shown),
    }
    Some(end + 1)
}

/// A scheme other than the allowed ones, or a protocol-relative target: shown as text.
fn refused(target: &str) -> bool {
    target.starts_with("//")
        || target
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .contains(':')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(body: &str) -> String {
        render(body, 1, &mut |t, _| Link::Href(t.to_string()))
    }
    #[test]
    fn ac05_headings_with_ids() {
        let h = plain("# The graph file\n\n### Sub `x`\n");
        assert!(
            h.contains("<h1 id=\"the-graph-file\">The graph file</h1>"),
            "{h}"
        );
        assert!(
            h.contains("<h3 id=\"sub-x\">Sub <code>x</code></h3>"),
            "{h}"
        );
        assert_eq!(slug("The graph file"), "the-graph-file");
        assert_eq!(slug("A-B, c!"), "a-b-c");
    }

    #[test]
    fn ac05_paragraph_inline() {
        let h = plain("one *em* and _em2_ and **strong** and `a<b`\nnext");
        assert_eq!(
            h,
            "<p>one <em>em</em> and <em>em2</em> and <strong>strong</strong> and <code>a&lt;b</code>\nnext</p>"
        );
        assert_eq!(plain("snake_case_name"), "<p>snake_case_name</p>");
        assert_eq!(plain("a [b] ( c ) *"), "<p>a [b] ( c ) *</p>");
        assert_eq!(plain("```\nunclosed"), "<pre><code>unclosed\n</code></pre>");
    }

    #[test]
    fn ac05_lists_and_nesting() {
        let h = plain("- a\n- b\n  - c\n* d\n\n1. x\n2. y\n");
        assert_eq!(
            h,
            "<ul><li>a</li><li>b<ul><li>c</li></ul></li><li>d</li></ul><ol><li>x</li><li>y</li></ol>"
        );
    }

    #[test]
    fn ac05_list_starting_with_a_deeper_item() {
        let h = plain("  - a\n- b\n");
        assert_eq!(h, "<ul><li>a</li><li>b</li></ul>");
    }

    #[test]
    fn ac05_wrapped_bullet_stays_in_one_li() {
        let h = plain("- A thing and its\n  acceptance criteria, built\n");
        assert_eq!(
            h,
            "<ul><li>A thing and its acceptance criteria, built</li></ul>"
        );
    }

    #[test]
    fn ac05_wrapped_numbered_item_stays_in_one_li() {
        let h = plain("1. First step that wraps\n   onto a second line\n2. Second step\n");
        assert_eq!(
            h,
            "<ol><li>First step that wraps onto a second line</li><li>Second step</li></ol>"
        );
    }

    #[test]
    fn ac05_blank_line_ends_list_before_paragraph() {
        let h = plain("- item\n\nParagraph");
        assert_eq!(h, "<ul><li>item</li></ul><p>Paragraph</p>");
    }

    #[test]
    fn ac05_continuation_line_link_reports_its_own_line() {
        let mut seen = Vec::new();
        let h = render("- see\n  [a](gone.md)\n", 5, &mut |t, l| {
            seen.push((t.to_string(), l));
            Link::Text
        });
        assert_eq!(seen, vec![("gone.md".to_string(), 6)]);
        assert_eq!(h, "<ul><li>see a</li></ul>");
    }

    #[test]
    fn ac05_table() {
        let h = plain("| A | B |\n|---|:-:|\n| 1 | `2` |\n");
        assert_eq!(
            h,
            "<table><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>1</td><td><code>2</code></td></tr></tbody></table>"
        );
    }

    #[test]
    fn ac05_code_and_mermaid_blocks() {
        let h = plain("```mermaid\ngraph TD; A-->B\n```\n```\n<b>\n```\nafter");
        assert!(
            h.contains("<pre><code>graph TD; A--&gt;B\n</code></pre>"),
            "{h}"
        );
        assert!(
            h.contains("<pre><code>&lt;b&gt;\n</code></pre><p>after</p>"),
            "{h}"
        );
    }

    #[test]
    fn ac05_links_and_resolve_lines() {
        let mut seen = Vec::new();
        let h = render(
            "para\n\nsee [a](x.md) and\n[b](y.md#top) [c](gone.md)",
            10,
            &mut |t, l| {
                seen.push((t.to_string(), l));
                if t == "gone.md" {
                    Link::Text
                } else {
                    Link::Href(format!("/{t}"))
                }
            },
        );
        assert_eq!(
            seen,
            vec![
                ("x.md".into(), 12),
                ("y.md#top".into(), 13),
                ("gone.md".into(), 13)
            ]
        );
        assert!(h.contains("<a href=\"/x.md\">a</a>"), "{h}");
        assert!(h.contains("<a href=\"/y.md#top\">b</a>"), "{h}");
        assert!(h.contains(" c</p>"), "{h}");
    }

    #[test]
    fn ac05_first_h1_skips_code() {
        assert_eq!(
            first_h1("```\n# no\n```\n## two\n# Yes\n"),
            Some("Yes".into())
        );
        assert_eq!(first_h1("text"), None);
    }

    #[test]
    fn ac05_tilde_block_holding_backticks_keeps_heading_in_code() {
        let text = "~~~\n```\n# H\n~~~\n# Real\n";
        let lines = lines_outside_code(text);
        let flags: Vec<bool> = lines.iter().map(|l| l.2).collect();
        assert_eq!(flags, vec![true, true, true, true, false]);
        assert_eq!(first_h1(text), Some("Real".into()));
        assert_eq!(first_h1("~~~\n```\n# H\n"), None);
    }

    #[test]
    fn thr01_raw_html_and_bad_links() {
        let h = plain(
            "<script>alert(1)</script>\n\n<img onerror=x>\n\n[j](javascript:x) [d](data:text/html,x) [p](//evil.test/x) [J](JavaScript:alert(1))",
        );
        assert!(!h.contains("<script"), "{h}");
        assert!(!h.contains("<img"), "{h}");
        assert!(!h.contains("href=\"javascript"), "{h}");
        assert!(
            !h.contains("href=\"data") && !h.contains("href=\"//"),
            "{h}"
        );
        assert!(h.contains("&lt;script&gt;"));
        assert!(h.contains("&lt;img onerror=x&gt;"));
    }

    #[test]
    fn thr01_external_links_kept_and_not_resolved() {
        let mut called = false;
        let h = render(
            "[w](https://aka.ms/vs/stable/vs_buildtools.exe) [m](mailto:a@b.test) [q](http://x.test/?a=\"b)",
            1,
            &mut |_, _| {
                called = true;
                Link::Text
            },
        );
        assert!(!called);
        assert!(
            h.contains("<a href=\"https://aka.ms/vs/stable/vs_buildtools.exe\">w</a>"),
            "{h}"
        );
        assert!(h.contains("href=\"mailto:a@b.test\""), "{h}");
        assert!(h.contains("&quot;b"), "{h}");
    }
}
