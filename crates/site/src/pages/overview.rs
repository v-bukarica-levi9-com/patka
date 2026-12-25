//! The Overview page.

use crate::{Context, Errors, Output};

pub(crate) fn render(_ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(
        out,
        errs,
        "index.html",
        crate::html::page(0, "Overview", ""),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_overview_page() {
        let html = crate::html::page(0, "Overview", "");
        assert!(html.contains("<h1>Overview</h1>"));
    }
}
