//! The pages of the site, held in memory until `write_to`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::BuildError;

#[derive(Debug, Default)]
pub struct Output {
    pages: BTreeMap<String, String>,
}

impl Output {
    /// Adds a page. A path that is empty, absolute or has a `.` or `..` component is refused.
    #[allow(dead_code)] // first caller: the page builders of T2
    pub fn add(&mut self, rel: &str, html: String) -> Result<(), String> {
        let ok = !rel.is_empty()
            && !Path::new(rel).is_absolute()
            && rel
                .split(['/', '\\'])
                .all(|part| !part.is_empty() && part != "." && part != "..");
        if !ok {
            return Err(format!("refused output path `{rel}`"));
        }
        self.pages.insert(rel.to_string(), html);
        Ok(())
    }

    /// Writes every page as `out_dir.join(rel)` and returns the page count.
    pub fn write_to(&self, out_dir: &Path) -> Result<usize, BuildError> {
        for (rel, html) in &self.pages {
            let path: PathBuf = out_dir.join(rel);
            let wrap = |source| BuildError::Write {
                path: path.clone(),
                source,
            };
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(wrap)?;
            }
            fs::write(&path, html).map_err(wrap)?;
        }
        Ok(self.pages.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THR-02: every written path starts with `out_dir`; escaping paths are refused.
    #[test]
    fn thr02_writes_only_under_out_dir() {
        let dir = std::env::temp_dir().join(format!("site-out-unit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut out = Output::default();
        assert!(out.add("../x", String::new()).is_err());
        assert!(out.add("/x", String::new()).is_err());
        assert!(out.add("", String::new()).is_err());
        assert!(out.add("a/./b", String::new()).is_err());
        out.add("a/b.html", "<p>".into()).unwrap();
        assert_eq!(out.write_to(&dir).unwrap(), 1);
        let file = dir.join("a/b.html");
        assert!(file.starts_with(&dir));
        assert_eq!(fs::read_to_string(file).unwrap(), "<p>");
        let _ = fs::remove_dir_all(&dir);
    }
}
