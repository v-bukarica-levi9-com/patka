//! The front-matter reader for roadmap, decision and spec files.

/// Splits a text into its front-matter pairs (in file order), the body and
/// the 1-based line number of the body's first line. Without front matter:
/// no pairs, the whole text, line 1.
pub(crate) fn split(text: &str) -> (Vec<(String, String)>, &str, usize) {
    let mut lines = text.split_inclusive('\n');
    let first = lines.next().unwrap_or("");
    if first.trim_end() != "---" {
        return (Vec::new(), text, 1);
    }
    let mut pairs = Vec::new();
    let mut offset = first.len();
    let mut non_empty: Vec<&str> = Vec::new();
    for (i, line) in lines.enumerate() {
        offset += line.len();
        let t = line.trim_end();
        if t == "---" {
            if let [one] = non_empty[..] {
                let one = one.trim();
                if one.starts_with('{') && one.ends_with('}') && one.len() >= 2 {
                    pairs = flow_pairs(&one[1..one.len() - 1]);
                }
            }
            return (pairs, &text[offset..], i + 3);
        }
        if !t.trim().is_empty() {
            non_empty.push(t);
        }
        if let Some((k, v)) = t.split_once(':') {
            pairs.push((k.trim().to_string(), unquote(v.trim()).to_string()));
        }
    }
    (Vec::new(), text, 1)
}

/// Reads the inside of a YAML flow mapping (`id: D-9, title: 'A, b'`).
/// A quote opens a quoted value only at the start of a token, so an
/// apostrophe inside plain text does not hide a comma.
fn flow_pairs(inner: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let (mut key, mut cur) = (None::<String>, String::new());
    let mut quote: Option<char> = None;
    let mut at_start = true;
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            cur.push(c);
            if c == q {
                if q == '\'' && chars.peek() == Some(&'\'') {
                    cur.push(chars.next().unwrap_or('\''));
                } else {
                    quote = None;
                }
            }
            continue;
        }
        match c {
            '"' | '\'' if at_start => {
                quote = Some(c);
                cur.push(c);
            }
            ':' if key.is_none() => {
                key = Some(std::mem::take(&mut cur));
                at_start = true;
            }
            ',' => {
                push_pair(&mut pairs, key.take(), &cur);
                cur.clear();
                at_start = true;
            }
            _ => {
                if !c.is_whitespace() {
                    at_start = false;
                }
                cur.push(c);
            }
        }
    }
    push_pair(&mut pairs, key, &cur);
    pairs
}

fn push_pair(pairs: &mut Vec<(String, String)>, key: Option<String>, value: &str) {
    if let Some(k) = key {
        let v = value.trim();
        let v = if v.len() >= 2 && v.starts_with('\'') && v.ends_with('\'') {
            v[1..v.len() - 1].replace("''", "'")
        } else {
            unquote(v).to_string()
        };
        pairs.push((unquote(k.trim()).to_string(), v));
    }
}

fn unquote(v: &str) -> &str {
    for q in ['"', '\''] {
        if v.len() >= 2 && v.starts_with(q) && v.ends_with(q) {
            return &v[1..v.len() - 1];
        }
    }
    v
}

/// The value of `key`, when present.
pub(crate) fn get<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

/// Items of an inline list such as `["003", "006"]`.
pub(crate) fn list(value: &str) -> Vec<String> {
    let inner = value.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(|s| unquote(s.trim()).to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_reads_pairs_in_order_and_body_line() {
        let (p, body, line) =
            split("---\nid: \"009\"\nfeature: x\ndepends_on: [\"003\", \"006\"]\n---\n\n# T\n");
        assert_eq!(p[0], ("id".into(), "009".into()));
        assert_eq!(p[1].0, "feature");
        assert_eq!(list(&p[2].1), ["003", "006"]);
        assert_eq!(body, "\n# T\n");
        assert_eq!(line, 6);
    }

    #[test]
    fn split_without_front_matter_returns_whole_text() {
        let (p, body, line) = split("# T\n");
        assert!(p.is_empty());
        assert_eq!((body, line), ("# T\n", 1));
        let (p, body, line) = split("---\nid: 1\nno end\n");
        assert!(p.is_empty());
        assert_eq!((body, line), ("---\nid: 1\nno end\n", 1));
    }

    #[test]
    fn ac05_flow_mapping_front_matter() {
        let (p, body, line) =
            split("---\n{id: D-9, title: 'A, b: c', status: decided}\n---\n# T\n");
        assert_eq!(
            p,
            [
                ("id".to_string(), "D-9".to_string()),
                ("title".to_string(), "A, b: c".to_string()),
                ("status".to_string(), "decided".to_string()),
            ]
        );
        assert_eq!((body, line), ("# T\n", 4));
        let (p, _, _) = split("---\n{title: 'It''s, ok', date: \"x, y\", n: don't}\n---\n");
        assert_eq!(get(&p, "title"), Some("It's, ok"));
        assert_eq!(get(&p, "date"), Some("x, y"));
        assert_eq!(get(&p, "n"), Some("don't"));
    }

    #[test]
    fn list_handles_empty_and_unquoted() {
        assert!(list("[]").is_empty());
        assert_eq!(list("[AC-25, 'AC-26']"), ["AC-25", "AC-26"]);
    }
}
