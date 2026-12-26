//! Step 4 of the input check: the counts of a typed graph against the limits (system spec 5.3, 10.1).
//! Only the first exceeded limit is reported, in this order: functions; then per function in file order
//! its params, its blocks, then per block its params and its ops.

use super::{Rejection, input_diagnostic, reject};
use crate::config::Limits;
use crate::diagnostic::{Diagnostic, DiagnosticCode, Location};
use crate::element_id;
use crate::graph::Graph;
use crate::status::Status;

/// One exceeded limit: the pointer of the list, the message and the place.
struct Over {
    pointer: String,
    message: String,
    element_id: Option<String>,
    location: Option<Location>,
}

/// Reject a graph whose counts pass a limit (`LIMIT_EXCEEDED`, `ERROR`). Exactly the limit passes.
pub fn check_counts(graph: &Graph, limits: &Limits) -> Result<(), Rejection> {
    match first_over(graph, limits) {
        None => Ok(()),
        Some(o) => {
            let mut d: Diagnostic =
                input_diagnostic(DiagnosticCode::LimitExceeded, Some(&o.pointer), o.message);
            d.element_id = o.element_id;
            d.location = o.location;
            d.graph_version = Some(graph.graph_version());
            Err(reject(Status::Error, d))
        }
    }
}

fn first_over(graph: &Graph, limits: &Limits) -> Option<Over> {
    if graph.functions.len() > limits.max_functions {
        return Some(Over {
            pointer: "/functions".to_string(),
            message: format!(
                "max_functions: the graph has {} functions, over the limit of {}",
                graph.functions.len(),
                limits.max_functions
            ),
            element_id: None,
            location: None,
        });
    }
    for (i, f) in graph.functions.iter().enumerate() {
        let fid = element_id::function(&f.id);
        if f.params.len() > limits.max_params {
            return Some(Over {
                pointer: format!("/functions/{i}/params"),
                message: format!(
                    "max_params: function \"{fid}\" has {} parameters, over the limit of {}",
                    f.params.len(),
                    limits.max_params
                ),
                element_id: Some(fid),
                location: None,
            });
        }
        if f.blocks.len() > limits.max_blocks {
            return Some(Over {
                pointer: format!("/functions/{i}/blocks"),
                message: format!(
                    "max_blocks: function \"{fid}\" has {} blocks, over the limit of {}",
                    f.blocks.len(),
                    limits.max_blocks
                ),
                element_id: Some(fid),
                location: None,
            });
        }
        for (j, b) in f.blocks.iter().enumerate() {
            let bid = element_id::block(&f.id, &b.id);
            let (list, n, max, word) = if b.params.len() > limits.max_params {
                ("params", b.params.len(), limits.max_params, "parameters")
            } else if b.ops.len() > limits.max_ops {
                ("ops", b.ops.len(), limits.max_ops, "operations")
            } else {
                continue;
            };
            return Some(Over {
                pointer: format!("/functions/{i}/blocks/{j}/{list}"),
                message: format!(
                    "max_{}: block \"{bid}\" has {n} {word}, over the limit of {max}",
                    if list == "ops" { "ops" } else { "params" }
                ),
                element_id: Some(bid),
                location: Some(Location {
                    function: f.id.clone(),
                    block: b.id.clone(),
                }),
            });
        }
    }
    None
}
