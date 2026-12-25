//! The Progress page.

use crate::{Context, Errors, Output};

pub(crate) fn render(_ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(
        out,
        errs,
        "progress.html",
        crate::html::page(0, "Progress", ""),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_progress_page() {
        let html = crate::html::page(0, "Progress", "");
        assert!(html.contains("<h1>Progress</h1>"));
    }
}
