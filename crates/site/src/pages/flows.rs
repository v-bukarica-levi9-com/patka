//! The Flows page.

use crate::{Context, Errors, Output};

pub(crate) fn render(_ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(out, errs, "flows.html", crate::html::planned_page("Flows"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_flows_page() {
        let html = crate::html::planned_page("Flows");
        assert!(html.contains("<h1>Flows</h1>"));
        assert!(html.contains("Planned: this page comes with the architecture model."));
    }
}
