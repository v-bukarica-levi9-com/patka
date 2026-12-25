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
    for (i, line) in lines.enumerate() {
        offset += line.len();
        let t = line.trim_end();
        if t == "---" {
            return (pairs, &text[offset..], i + 3);
        }
        if let Some((k, v)) = t.split_once(':') {
            pairs.push((k.trim().to_string(), unquote(v.trim()).to_string()));
        }
    }
    (Vec::new(), text, 1)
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
    fn list_handles_empty_and_unquoted() {
        assert!(list("[]").is_empty());
        assert_eq!(list("[AC-25, 'AC-26']"), ["AC-25", "AC-26"]);
    }
}
