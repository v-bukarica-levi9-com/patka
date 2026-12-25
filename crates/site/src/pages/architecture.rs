//! The Architecture page.

use crate::{Context, Errors, Output};

pub(crate) fn render(_ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(
        out,
        errs,
        "architecture.html",
        crate::html::planned_page("Architecture"),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_architecture_page() {
        let html = crate::html::planned_page("Architecture");
        assert!(html.contains("<h1>Architecture</h1>"));
        assert!(html.contains("Planned: this page comes with the architecture model."));
    }
}
