//! The HTML shell every page uses, and the escaping of text.

/// The six top pages: label and file name.
const NAV: [(&str, &str); 6] = [
    ("Overview", "index.html"),
    ("Architecture", "architecture.html"),
    ("Flows", "flows.html"),
    ("Data", "data.html"),
    ("Progress", "progress.html"),
    ("Documents", "documents.html"),
];

const STYLE: &str = "body{font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;\
max-width:60rem;margin:0 auto;padding:1rem;line-height:1.5}\
nav ul{display:flex;flex-wrap:wrap;gap:1rem;list-style:none;padding:0}\
pre,code{font-family:ui-monospace,Menlo,Consolas,monospace}\
pre{overflow-x:auto;background:#f5f5f5;padding:.75rem}code{overflow-wrap:anywhere}\
table{display:block;overflow-x:auto;border-collapse:collapse;margin:1rem 0}\
th,td{border:1px solid #ccc;padding:.3rem .6rem;text-align:left;vertical-align:top}\
th{background:#f5f5f5}svg{max-width:100%;height:auto}";

/// Escapes text for an HTML text node or a quoted attribute value.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// A whole page. `depth` is how many folders below the site root the page lies.
/// `body` is HTML that the caller has already escaped.
pub fn page(depth: usize, title: &str, body: &str) -> String {
    let prefix = "../".repeat(depth);
    let links: String = NAV
        .iter()
        .map(|(label, file)| format!("<li><a href=\"{prefix}{file}\">{label}</a></li>"))
        .collect();
    let title = escape(title);
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{title}</title><style>{STYLE}</style></head><body>\
<nav aria-label=\"Site\"><ul>{links}</ul></nav><main><h1>{title}</h1>{body}</main></body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NFR-04: the shell has a language, one h1, six nav links and no external URL.
    #[test]
    fn nfr04_shell() {
        let html = page(1, "Title", "<p>x</p>");
        assert!(html.starts_with("<!doctype html><html lang=\"en\">"));
        assert_eq!(html.matches("<h1").count(), 1);
        assert_eq!(html.matches("<li><a href=\"../").count(), 6);
        assert!(html.contains("href=\"../index.html\""));
        assert!(!html.contains("http://") && !html.contains("https://"));
    }

    #[test]
    fn nfr04_escapes_script() {
        assert_eq!(
            escape("<script>\"a\" & 'b'</script>"),
            "&lt;script&gt;&quot;a&quot; &amp; &#39;b&#39;&lt;/script&gt;"
        );
        assert!(!page(0, "<script>", "").contains("<script>"));
    }
}
