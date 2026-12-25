//! One module per page; each has `render`.

pub mod architecture;
pub mod data;
pub mod document;
pub mod documents;
pub mod flows;
pub mod overview;
pub mod progress;

use crate::{Context, Errors, Output};

/// Runs every page renderer.
pub fn render_all(ctx: &Context, out: &mut Output, errs: &mut Errors) {
    overview::render(ctx, out, errs);
    architecture::render(ctx, out, errs);
    flows::render(ctx, out, errs);
    data::render(ctx, out, errs);
    progress::render(ctx, out, errs);
    documents::render(ctx, out, errs);
    document::render(ctx, out, errs);
}

/// Adds a page to the output; a refused path becomes a source error.
pub(crate) fn add(out: &mut Output, errs: &mut Errors, rel: &str, html: String) {
    if let Err(message) = out.add(rel, html) {
        errs.push(rel, None, message);
    }
}
