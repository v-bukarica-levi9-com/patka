//! AC-08: the count step of the graph input check.

mod common;

use model::config::Limits;
use model::diagnostic::{DiagnosticCode, Severity};
use model::graph::{Block, Function, Graph, Operation, Param};
use model::input::check_counts;
use model::status::Status;

fn example() -> Graph {
    serde_json::from_value(common::example_graph()).expect("the example parses")
}

fn param(n: usize) -> Param {
    Param {
        id: format!("p{n}"),
        ty: example().functions[0].params[0].ty,
    }
}

fn op_of(g: &Graph) -> Operation {
    g.functions
        .iter()
        .flat_map(|f| &f.blocks)
        .find_map(|b| b.ops.first().cloned())
        .expect("the example has an op")
}

/// A graph of `nf` functions copied from the first, each with `nb` copies of its first block.
fn sized(nf: usize) -> Graph {
    let mut g = example();
    let f0 = g.functions[0].clone();
    g.functions = (0..nf)
        .map(|i| Function {
            id: format!("f{i}"),
            ..f0.clone()
        })
        .collect();
    g
}

fn fill_params(v: &mut Vec<Param>, n: usize) {
    *v = (0..n).map(param).collect();
}

fn one(g: &Graph, l: &Limits) -> model::diagnostic::Diagnostic {
    let r = check_counts(g, l).unwrap_err();
    assert_eq!(r.status, Status::Error);
    assert_eq!(r.diagnostics.len(), 1);
    let d = r.diagnostics[0].clone();
    assert_eq!(d.code, DiagnosticCode::LimitExceeded);
    assert_eq!(d.severity, Severity::Error);
    d
}

fn blocks(f: &mut Function, n: usize) {
    let b0: Block = f.blocks[0].clone();
    f.blocks = (0..n)
        .map(|i| Block {
            id: format!("b{i}"),
            ..b0.clone()
        })
        .collect();
}

#[test]
fn ac08_example_passes_the_defaults() {
    assert!(check_counts(&example(), &Limits::default()).is_ok());
}

#[test]
fn ac08_functions_equal_ok_one_over_rejected() {
    let l = Limits::default();
    assert!(check_counts(&sized(256), &l).is_ok());
    let d = one(&sized(257), &l);
    assert_eq!(
        d.message,
        "max_functions: the graph has 257 functions, over the limit of 256"
    );
    assert_eq!(d.json_pointer.as_deref(), Some("/functions"));
    assert_eq!(d.element_id, None);
    assert_eq!(d.location, None);
    assert_eq!(d.graph_version, Some(1));
}

#[test]
fn ac08_max_functions_2_on_the_example() {
    let l = Limits {
        max_functions: 2,
        ..Limits::default()
    };
    let g = example();
    assert!(g.functions.len() > 2);
    let d = one(&g, &l);
    assert!(d.message.starts_with("max_functions: the graph has "));
    assert!(d.message.ends_with("over the limit of 2"));
}

#[test]
fn ac08_blocks_equal_ok_one_over_rejected() {
    let l = Limits::default();
    let mut g = sized(1);
    blocks(&mut g.functions[0], 256);
    assert!(check_counts(&g, &l).is_ok());
    blocks(&mut g.functions[0], 257);
    let d = one(&g, &l);
    assert_eq!(
        d.message,
        "max_blocks: function \"f0\" has 257 blocks, over the limit of 256"
    );
    assert_eq!(d.json_pointer.as_deref(), Some("/functions/0/blocks"));
    assert_eq!(d.element_id.as_deref(), Some("f0"));
    assert_eq!(d.location, None);
}

#[test]
fn ac08_ops_equal_ok_one_over_rejected() {
    let l = Limits::default();
    let mut g = sized(1);
    let op = op_of(&g);
    g.functions[0].blocks[0].ops = vec![op.clone(); 1024];
    assert!(check_counts(&g, &l).is_ok());
    g.functions[0].blocks[0].ops = vec![op; 1025];
    let d = one(&g, &l);
    let b = &g.functions[0].blocks[0].id;
    assert_eq!(
        d.message,
        format!("max_ops: block \"f0/{b}\" has 1025 operations, over the limit of 1024")
    );
    assert_eq!(d.json_pointer.as_deref(), Some("/functions/0/blocks/0/ops"));
    assert_eq!(d.element_id, Some(format!("f0/{b}")));
    let loc = d.location.unwrap();
    assert_eq!(
        (loc.function.as_str(), loc.block.as_str()),
        ("f0", b.as_str())
    );
}

#[test]
fn ac08_function_params_equal_ok_one_over_rejected() {
    let l = Limits::default();
    let mut g = sized(1);
    fill_params(&mut g.functions[0].params, 16);
    assert!(check_counts(&g, &l).is_ok());
    fill_params(&mut g.functions[0].params, 17);
    let d = one(&g, &l);
    assert_eq!(
        d.message,
        "max_params: function \"f0\" has 17 parameters, over the limit of 16"
    );
    assert_eq!(d.json_pointer.as_deref(), Some("/functions/0/params"));
    assert_eq!(d.element_id.as_deref(), Some("f0"));
    assert_eq!(d.location, None);
}

#[test]
fn ac08_block_params_equal_ok_one_over_rejected() {
    let l = Limits::default();
    let mut g = sized(1);
    fill_params(&mut g.functions[0].blocks[0].params, 16);
    assert!(check_counts(&g, &l).is_ok());
    fill_params(&mut g.functions[0].blocks[0].params, 17);
    let d = one(&g, &l);
    let b = &g.functions[0].blocks[0].id;
    assert_eq!(
        d.message,
        format!("max_params: block \"f0/{b}\" has 17 parameters, over the limit of 16")
    );
    assert_eq!(
        d.json_pointer.as_deref(),
        Some("/functions/0/blocks/0/params")
    );
    assert_eq!(d.element_id, Some(format!("f0/{b}")));
    assert!(d.location.is_some());
}

#[test]
fn ac08_graph_version_4_and_absent() {
    let l = Limits::default();
    let mut g = sized(257);
    assert_eq!(one(&g, &l).graph_version, Some(1));
    g.version = Some(4);
    assert_eq!(one(&g, &l).graph_version, Some(4));
}

#[test]
fn ac08_order_functions_first_then_file_order() {
    let l = Limits {
        max_functions: 2,
        max_blocks: 1,
        max_ops: 1,
        max_params: 1,
        ..Limits::default()
    };
    // Every limit exceeded in every place: the function count wins.
    let mut g = sized(3);
    for f in &mut g.functions {
        fill_params(&mut f.params, 2);
        blocks(f, 2);
        fill_params(&mut f.blocks[0].params, 2);
        let op = op_of(&example());
        f.blocks[0].ops = vec![op; 2];
    }
    assert!(one(&g, &l).message.starts_with("max_functions"));
    g.functions.truncate(2);
    // Then function params, blocks, block params, block ops.
    assert!(
        one(&g, &l)
            .message
            .starts_with("max_params: function \"f0\"")
    );
    fill_params(&mut g.functions[0].params, 1);
    assert!(
        one(&g, &l)
            .message
            .starts_with("max_blocks: function \"f0\"")
    );
    g.functions[0].blocks.truncate(1);
    assert!(one(&g, &l).message.starts_with("max_params: block \"f0/"));
    fill_params(&mut g.functions[0].blocks[0].params, 1);
    assert!(one(&g, &l).message.starts_with("max_ops: block \"f0/"));
    g.functions[0].blocks[0].ops.truncate(1);
    // Function f0 is clean; the next place in file order is f1.
    let d = one(&g, &l);
    assert_eq!(d.element_id.as_deref(), Some("f1"));
    assert!(d.message.starts_with("max_params: function \"f1\""));
}
