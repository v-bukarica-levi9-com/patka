//! The Documents page.

use crate::{Context, Errors, Output};

pub(crate) fn render(_ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(
        out,
        errs,
        "documents.html",
        crate::html::page(0, "Documents", ""),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_documents_page() {
        let html = crate::html::page(0, "Documents", "");
        assert!(html.contains("<h1>Documents</h1>"));
    }
}
