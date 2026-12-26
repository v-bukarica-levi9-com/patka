//! The Data page (AC-14, SITE-09).

use std::fmt::Write as _;
use std::path::Path;

use crate::html::{escape, page};
use crate::model::Data;
use crate::{Context, Errors, Output};

/// Where the site lies under the repository root (A-07).
const SITE_PAGE: &str = "target/site/data.html";

pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    let html = page(0, "Data", &body(ctx, errs));
    super::add(out, errs, "data.html", html);
}

fn body(ctx: &Context, errs: &mut Errors) -> String {
    let mut html = String::new();
    for d in &ctx.model.data {
        section(&mut html, &ctx.repo_root, d, errs);
    }
    html.push_str("<section><h2>Schema files</h2>");
    html.push_str(&file_list(&ctx.repo_root));
    html.push_str("</section>");
    html
}

fn section(html: &mut String, root: &Path, d: &Data, errs: &mut Errors) {
    let _ = write!(html, "<section><h2>{}</h2>", escape(&d.name));
    let read = if crate::model::path_exists_inside(root, &d.schema) {
        std::fs::read_to_string(root.join(&d.schema))
    } else {
        Err(std::io::ErrorKind::PermissionDenied.into())
    };
    match read {
        Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(schema) => html.push_str(&property_table(&schema)),
            Err(e) => errs.push(&d.schema, None, e.to_string()),
        },
        Err(_) => planned(html, d),
    }
    html.push_str("</section>");
}

fn planned(html: &mut String, d: &Data) {
    let _ = write!(
        html,
        "<p>planned: roadmap row <a href=\"progress.html#row-{row}\">{row}</a>; \
see <a href=\"docs/README.html#{slug}\">{section}</a> in the README.</p>",
        row = escape(&d.row),
        slug = escape(&crate::markdown::slug(&d.readme_section)),
        section = escape(&d.readme_section),
    );
}

fn property_table(schema: &serde_json::Value) -> String {
    let required: Vec<&str> = schema
        .get("required")
        .and_then(|r| r.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let mut html = String::from(
        "<table><thead><tr><th>Property</th><th>Type</th><th>Required</th></tr></thead><tbody>",
    );
    if let Some(props) = schema.get("properties").and_then(|p| p.as_object()) {
        for (name, prop) in props {
            let _ = write!(
                html,
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                escape(name),
                escape(&type_text(prop)),
                if required.contains(&name.as_str()) {
                    "yes"
                } else {
                    "no"
                }
            );
        }
    }
    html.push_str("</tbody></table>");
    html
}

fn type_text(prop: &serde_json::Value) -> String {
    match prop.get("type") {
        Some(serde_json::Value::String(t)) => t.clone(),
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" | "),
        _ => "-".to_string(),
    }
}

fn file_list(root: &Path) -> String {
    let mut files = Vec::new();
    walk(root, "schemas", &mut files);
    files.sort();
    let mut html = String::from("<ul>");
    for f in files {
        let href = crate::links::rel_href(SITE_PAGE, &f);
        let _ = write!(
            html,
            "<li><a href=\"{}\">{}</a></li>",
            escape(&href),
            escape(&f)
        );
    }
    html.push_str("</ul>");
    html
}

/// Collects the files under `rel` (relative to `root`), without following links.
fn walk(root: &Path, rel: &str, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(root.join(rel)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{rel}/{name}");
        match entry.file_type() {
            Ok(t) if t.is_dir() => walk(root, &path, files),
            Ok(t) if t.is_file() => files.push(path),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::tests::{ctx, fixture};

    fn data(name: &str, row: &str, section: &str, schema: &str) -> Data {
        Data {
            name: name.into(),
            schema: schema.into(),
            row: row.into(),
            readme_section: section.into(),
        }
    }

    /// AC-14: today's repository has two planned sections; the graph schema exists (002).
    #[test]
    fn ac14_real_repository_is_planned() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut errs = Errors::default();
        let m = crate::model::load(&root, &mut errs).unwrap();
        let mut c = ctx(&root, &[]);
        c.model.data = m.data;
        let html = body(&c, &mut errs);
        assert_eq!(errs.len(), 0);
        assert_eq!(html.matches("planned:").count(), 2);
        for (row, slug) in [
            ("007", "the-behaviour-contract"),
            ("012", "statuses-and-checks"),
        ] {
            assert!(html.contains(&format!("href=\"progress.html#row-{row}\"")));
            assert!(html.contains(&format!("href=\"docs/README.html#{slug}\"")));
        }
        assert!(html.contains(">schemas/graph-0.1.schema.json<"));
        assert!(html.contains(">schemas/cli-output-0.1.schema.json<"));
        assert!(html.contains(">schemas/cli/version-0.1.schema.json<"));
        assert!(html.contains("href=\"../../schemas/cli-output-0.1.schema.json\""));
    }

    /// AC-14: an existing schema gives a table of its top-level properties.
    #[test]
    fn ac14_table_rows() {
        let root = fixture(
            "data-table",
            &[(
                "schemas/graph-0.1.schema.json",
                r#"{"required":["schemaVersion","functions"],"properties":{
                "schemaVersion":{"type":"string"},"version":{"type":"integer"},
                "functions":{"type":"array"}}}"#,
            )],
        );
        let mut c = ctx(&root, &[]);
        c.model.data = vec![data("Graph", "002", "x", "schemas/graph-0.1.schema.json")];
        let mut errs = Errors::default();
        let html = body(&c, &mut errs);
        assert_eq!(errs.len(), 0);
        assert!(!html.contains("planned"));
        for row in [
            "<tr><td>schemaVersion</td><td>string</td><td>yes</td></tr>",
            "<tr><td>version</td><td>integer</td><td>no</td></tr>",
            "<tr><td>functions</td><td>array</td><td>yes</td></tr>",
        ] {
            assert!(html.contains(row), "{row}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// THR-02: a `../` schema outside the root is not read.
    #[test]
    fn thr02_parent_schema_is_not_shown() {
        let root = fixture("data-thr02/root", &[("keep", "x")]);
        let outside = root
            .parent()
            .unwrap()
            .join(format!("outside-{}.json", std::process::id()));
        std::fs::write(
            &outside,
            r#"{"properties":{"secretProp":{"type":"string"}}}"#,
        )
        .unwrap();
        let mut c = ctx(&root, &[]);
        let rel = format!("../{}", outside.file_name().unwrap().to_str().unwrap());
        c.model.data = vec![data("G", "002", "x", &rel)];
        let mut errs = Errors::default();
        let html = body(&c, &mut errs);
        assert!(!html.contains("secretProp"));
        assert!(html.contains("planned"));
        let _ = std::fs::remove_file(&outside);
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    /// AC-14: a schema that is not JSON is a source error named by its path.
    #[test]
    fn ac14_invalid_json_is_a_source_error() {
        let root = fixture("data-bad", &[("schemas/g.json", "{nope")]);
        let mut c = ctx(&root, &[]);
        c.model.data = vec![data("G", "002", "x", "schemas/g.json")];
        let mut errs = Errors::default();
        body(&c, &mut errs);
        let list = errs.into_sorted();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].file, "schemas/g.json");
        let _ = std::fs::remove_dir_all(&root);
    }
}
