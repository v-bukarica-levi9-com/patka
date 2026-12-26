//! The model crate: the types shared by all crates (the CLI output envelope, statuses, diagnostics, versions,
//! graph types, element IDs, input limits and the input check).

pub mod config;
pub mod diagnostic;
pub mod element_id;
pub mod events;
pub mod graph;
pub mod input;
pub mod output;
pub mod status;
pub mod versions;
