//! The Data page.

use crate::{Context, Errors, Output};

pub(crate) fn render(_ctx: &Context, out: &mut Output, errs: &mut Errors) {
    super::add(out, errs, "data.html", crate::html::planned_page("Data"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_data_page() {
        let html = crate::html::planned_page("Data");
        assert!(html.contains("<h1>Data</h1>"));
        assert!(html.contains("Planned: this page comes with the architecture model."));
    }
}
