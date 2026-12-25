//! Gate tests of the whole build: same bytes twice, no remote resources, working links (AC-16, AC-02, NFR-01..04, THR-02).
mod common;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use common::{TempDir, files, repo_root};

const TOP: [&str; 6] = [
    "index.html",
    "architecture.html",
    "flows.html",
    "data.html",
    "progress.html",
    "documents.html",
];

fn build_into(t: &TempDir) {
    if let Err(e) = site::build(&repo_root(), t.path()) {
        match e {
            site::BuildError::Source(errors) => {
                let lines: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
                panic!("build failed:\n{}", lines.join("\n"));
            }
            other => panic!("build failed: {other:?}"),
        }
    }
}

#[test]
fn ac16_builds_twice_identically() {
    let a = TempDir::new("gate-a");
    let b = TempDir::new("gate-b");
    let start = Instant::now();
    build_into(&a);
    build_into(&b);
    assert!(
        start.elapsed() < Duration::from_secs(60),
        "two builds took {:?}",
        start.elapsed()
    );
    let (fa, fb) = (files(a.path()), files(b.path()));
    assert_eq!(fa, fb, "the two builds wrote different file lists");
    for f in &fa {
        let (x, y) = (
            fs::read(a.path().join(f)).unwrap(),
            fs::read(b.path().join(f)).unwrap(),
        );
        assert!(x == y, "first differing file: {f}");
    }
}

/// Values of `attr="..."` in `html`, with the tag name before it.
fn attrs(html: &str, attr: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let needle = format!("{attr}=\"");
    for (i, _) in html.match_indices(&needle) {
        let before = &html[..i];
        let Some(lt) = before.rfind('<') else {
            continue;
        };
        if before[lt..].contains('>') {
            continue;
        }
        let tag: String = before[lt + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        let rest = &html[i + needle.len()..];
        if let Some(end) = rest.find('"') {
            out.push((tag.to_lowercase(), rest[..end].to_string()));
        }
    }
    out
}

fn is_remote(v: &str) -> bool {
    v.starts_with("http:") || v.starts_with("https:") || v.starts_with("//")
}

fn resolves(out: &Path, page: &str, target: &str) -> bool {
    let target = target.split('#').next().unwrap_or("");
    let target = target.split('?').next().unwrap_or("");
    let base = Path::new(page).parent().unwrap_or(Path::new(""));
    let mut parts: Vec<String> = Vec::new();
    for c in base.join(target).components() {
        match c.as_os_str().to_str().unwrap() {
            "." => {}
            ".." => {
                if parts.last().is_none_or(|l| l == "..") {
                    parts.push("..".into());
                } else {
                    parts.pop();
                }
            }
            s => parts.push(s.to_string()),
        }
    }
    if parts.first().map(String::as_str) != Some("..") {
        return out.join(parts.join("/")).is_file();
    }
    // A target that leaves the output folder is read against <repo>/target/site (A-07).
    let mut p = repo_root().join("target/site");
    for seg in &parts {
        if seg == ".." {
            p.pop();
        } else {
            p.push(seg);
        }
    }
    p.starts_with(repo_root()) && p.is_file()
}

#[test]
fn ac02_no_remote_resources_and_links_resolve() {
    let t = TempDir::new("gate-links");
    build_into(&t);
    let mut bad = Vec::new();
    for f in files(t.path()) {
        if !(f.ends_with(".html") || f.ends_with(".js")) {
            continue;
        }
        let text = fs::read_to_string(t.path().join(&f)).unwrap();
        // Only code can load something: a document may name these calls in its text.
        let code = if f.ends_with(".js") {
            text.clone()
        } else {
            text.split("<script")
                .skip(1)
                .filter_map(|s| s.split("</script>").next())
                .collect()
        };
        for banned in ["fetch(", "XMLHttpRequest", "import("] {
            if code.contains(banned) {
                bad.push(format!("{f}: uses {banned}"));
            }
        }
        if !f.ends_with(".html") {
            continue;
        }
        for attr in ["src", "href"] {
            for (tag, v) in attrs(&text, attr) {
                if ["script", "link", "img", "iframe"].contains(&tag.as_str()) && is_remote(&v) {
                    bad.push(format!("{f}: remote {tag} {attr}={v}"));
                }
                if v.starts_with('#') || is_remote(&v) || v.starts_with("mailto:") {
                    continue;
                }
                if !resolves(t.path(), &f, &v) {
                    bad.push(format!("{f}: {attr}={v} does not resolve"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn nfr04_top_pages() {
    let t = TempDir::new("gate-top");
    build_into(&t);
    for page in TOP {
        let text = fs::read_to_string(t.path().join(page)).unwrap();
        assert!(text.contains("lang=\"en\""), "{page}: no lang");
        assert_eq!(text.matches("<h1").count(), 1, "{page}: h1 count");
        let mut ids: Vec<String> = attrs(&text, "id").into_iter().map(|(_, v)| v).collect();
        let total = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), total, "{page}: duplicate id");
        let nav = &text[text.find("<nav").expect("nav")..text.find("</nav>").expect("nav end")];
        for target in TOP {
            assert!(
                nav.contains(&format!("href=\"{target}\"")),
                "{page}: nav lacks {target}"
            );
        }
    }
}

#[test]
fn thr02_writes_only_under_out_dir() {
    let t = TempDir::new("gate-thr02");
    let before = site_entries();
    build_into(&t);
    let listed = files(t.path());
    assert!(!listed.is_empty());
    for f in &listed {
        assert!(t.path().join(f).starts_with(t.path()), "{f}");
        assert!(!f.starts_with(".."), "{f}");
    }
    let after = site_entries();
    let new: Vec<_> = after.iter().filter(|e| !before.contains(e)).collect();
    let mine = t.path().file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        new.iter().all(|e| **e == mine),
        "unexpected new entries: {new:?}"
    );
}

fn site_entries() -> Vec<String> {
    let parent = std::env::temp_dir();
    let mut v: Vec<String> = fs::read_dir(parent)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("site-") && n.contains("gate-thr02"))
        .collect();
    v.sort();
    v
}
