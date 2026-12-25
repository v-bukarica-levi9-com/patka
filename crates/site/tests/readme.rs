//! README documents the site (AC-18).
mod common;

fn readme() -> String {
    std::fs::read_to_string(common::repo_root().join("README.md")).unwrap()
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let start = text.find(heading).unwrap_or_else(|| panic!("no {heading}"));
    let rest = &text[start + heading.len()..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

#[test]
fn ac18_readme_has_project_site_section() {
    let r = readme();
    let s = section(&r, "\n## Project site");
    assert!(s.contains("cargo run --locked -p site"));
    assert!(s.contains("target/site/index.html"));
}

#[test]
fn ac18_more_documents_names_the_site() {
    let r = readme();
    let s = section(&r, "\n## More documents");
    assert!(s.contains("target/site/index.html") && s.contains("cargo run --locked -p site"));
}
