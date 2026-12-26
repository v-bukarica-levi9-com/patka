//! The schema step and `check_graph` (AC-01(c) to AC-06, AC-08, NFR-01, THR-02 to THR-04).

mod common;

use model::config::Limits;
use model::diagnostic::{Diagnostic, DiagnosticCode};
use model::input::{Rejection, check_graph};
use model::status::Status;
use serde_json::{Value, json};

fn run(v: &Value) -> Result<model::graph::Graph, Rejection> {
    check_graph(v.to_string().as_bytes(), &Limits::default())
}

fn first_function(g: &Value) -> Value {
    g["functions"][0].clone()
}

/// The example with `n` functions, ids `f0`, `f1`, ...
fn with_functions(n: usize, id: impl Fn(usize) -> String) -> Value {
    let mut g = common::example_graph();
    let f0 = first_function(&g);
    let list: Vec<Value> = (0..n)
        .map(|i| {
            let mut f = f0.clone();
            f["id"] = json!(id(i));
            f
        })
        .collect();
    g["functions"] = Value::Array(list);
    g
}

fn pointers(d: &[Diagnostic]) -> Vec<String> {
    d.iter().map(|x| x.json_pointer.clone().unwrap()).collect()
}

// AC-01(c)
#[test]
fn ac01_example_gives_three_functions_and_no_diagnostic() {
    let g = run(&common::example_graph()).expect("the example is accepted");
    let ids: Vec<&str> = g.functions.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["sumTo", "minimum", "boundedSum"]);
}

// AC-02, AC-03, AC-04: the check and the schema file agree on every case.
#[test]
fn ac02_ac04_shape_cases_agree_with_the_schema_file() {
    let schema = common::graph_schema();
    for case in common::graph_cases::graph_shape_cases() {
        let result = run(&case.graph);
        let schema_ok = schema.is_valid(&case.graph);
        match case.pointer {
            None => {
                assert!(result.is_ok(), "{}: {:?}", case.name, result.err());
                assert!(schema_ok, "{}: schema file rejects", case.name);
            }
            Some(p) => {
                let r = result.expect_err(case.name);
                assert_eq!(r.status, Status::Fail, "{}", case.name);
                let first = r
                    .diagnostics
                    .iter()
                    .find(|d| d.code == DiagnosticCode::SchemaInvalid)
                    .unwrap_or_else(|| panic!("{}: no SCHEMA_INVALID", case.name));
                assert_eq!(first.json_pointer.as_deref(), Some(p), "{}", case.name);
                assert!(!schema_ok, "{}: schema file accepts", case.name);
            }
        }
    }
}

// AC-05
#[test]
fn ac05_two_bad_ids_are_sorted() {
    let mut g = common::example_graph();
    g["functions"][1]["id"] = json!("1bad");
    g["functions"][0]["id"] = json!("2bad");
    let r = run(&g).unwrap_err();
    assert_eq!(r.status, Status::Fail);
    let p = pointers(&r.diagnostics);
    assert_eq!(p, ["/functions/0/id", "/functions/1/id"]);
}

// AC-05, THR-02
#[test]
fn ac05_150_bad_ids_give_exactly_100_sorted_diagnostics() {
    let g = with_functions(150, |_| "1bad".to_string());
    let r = run(&g).unwrap_err();
    assert_eq!(r.diagnostics.len(), 100);
    let keys: Vec<(String, String)> = r
        .diagnostics
        .iter()
        .map(|d| (d.json_pointer.clone().unwrap(), d.message.clone()))
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
    assert!(
        r.diagnostics
            .iter()
            .all(|d| d.message.chars().count() <= 200)
    );
}

// AC-05, THR-04: a long bad value still gives short messages.
#[test]
fn ac05_messages_are_capped_at_200_chars() {
    let mut g = common::example_graph();
    g["functions"][0]["id"] = json!("x".repeat(5000) + "!");
    let r = run(&g).unwrap_err();
    assert!(
        r.diagnostics
            .iter()
            .all(|d| d.message.chars().count() <= 200)
    );
}

// AC-05, NFR-01
#[test]
fn ac05_same_input_twice_gives_equal_diagnostics() {
    let g = with_functions(30, |_| "1bad".to_string());
    assert_eq!(run(&g).unwrap_err(), run(&g).unwrap_err());
}

// AC-06
#[test]
fn ac06_version_02_with_shl_gives_only_version_unsupported() {
    let mut g = common::example_graph();
    g["schemaVersion"] = json!("0.2");
    g["functions"][0]["blocks"][1]["ops"][0]["op"] = json!("shl");
    let r = run(&g).unwrap_err();
    assert_eq!(r.status, Status::Error);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].code, DiagnosticCode::VersionUnsupported);
}

// AC-08: a schema error wins over the counts.
#[test]
fn ac08_schema_error_wins_over_limit() {
    let mut g = with_functions(257, |i| format!("f{i}"));
    g["functions"][0]["id"] = json!("1bad");
    let r = run(&g).unwrap_err();
    assert_eq!(r.status, Status::Fail);
    assert!(
        r.diagnostics
            .iter()
            .all(|d| d.code == DiagnosticCode::SchemaInvalid)
    );
}

// AC-08
#[test]
fn ac08_257_functions_give_limit_exceeded() {
    let g = with_functions(257, |i| format!("f{i}"));
    let r = run(&g).unwrap_err();
    assert_eq!(r.status, Status::Error);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].code, DiagnosticCode::LimitExceeded);
    assert_eq!(r.diagnostics[0].json_pointer.as_deref(), Some("/functions"));
}
