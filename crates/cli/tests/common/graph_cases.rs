//! The graph shape cases of AC-02, AC-03 and AC-04: one table, run by the schema-file test and
//! the input-check test. Each case is the example graph with one change.

use serde_json::{Value, json};

use super::{example_graph, remove_at, set_at};

/// One row of the spec's tables. `pointer` is the JSON pointer of the `SCHEMA_INVALID`
/// diagnostic; `None` means the graph is accepted.
pub struct ShapeCase {
    pub name: &'static str,
    pub graph: Value,
    pub pointer: Option<&'static str>,
}

const ARG0: &str = "/functions/0/blocks/0/term/args/0";
const OP: &str = "/functions/0/blocks/1/ops/0";
const TERM: &str = "/functions/0/blocks/3/term";

/// Add an object member that is not there yet; panics with the pointer when the parent is not
/// an object.
fn insert_at(graph: &mut Value, parent: &str, key: &str, new: Value) {
    graph
        .pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .unwrap_or_else(|| panic!("pointer is not an object: {parent}"))
        .insert(key.to_string(), new);
}

fn set_case(
    name: &'static str,
    pointer: &str,
    new: Value,
    expected: Option<&'static str>,
) -> ShapeCase {
    let mut graph = example_graph();
    set_at(&mut graph, pointer, new);
    ShapeCase {
        name,
        graph,
        pointer: expected,
    }
}

fn remove_case(name: &'static str, pointer: &str, expected: &'static str) -> ShapeCase {
    let mut graph = example_graph();
    remove_at(&mut graph, pointer);
    ShapeCase {
        name,
        graph,
        pointer: Some(expected),
    }
}

fn insert_case(
    name: &'static str,
    parent: &str,
    key: &str,
    new: Value,
    expected: &'static str,
) -> ShapeCase {
    let mut graph = example_graph();
    insert_at(&mut graph, parent, key, new);
    ShapeCase {
        name,
        graph,
        pointer: Some(expected),
    }
}

/// AC-02: i64 and bool operands at `ARG0`.
fn operand_cases() -> Vec<ShapeCase> {
    let i64_ptr: &'static str = "/functions/0/blocks/0/term/args/0/i64";
    let bool_ptr: &'static str = "/functions/0/blocks/0/term/args/0/bool";
    let mut v = vec![
        set_case("ac02 i64 zero string", ARG0, json!({"i64": "0"}), None),
        set_case(
            "ac02 i64 min accepted",
            ARG0,
            json!({"i64": "-9223372036854775808"}),
            None,
        ),
        set_case(
            "ac02 i64 max accepted",
            ARG0,
            json!({"i64": "9223372036854775807"}),
            None,
        ),
        set_case(
            "ac02 i64 JSON number 0",
            ARG0,
            json!({"i64": 0}),
            Some(i64_ptr),
        ),
        set_case(
            "ac02 i64 max plus one",
            ARG0,
            json!({"i64": "9223372036854775808"}),
            Some(i64_ptr),
        ),
        set_case(
            "ac02 i64 min minus one",
            ARG0,
            json!({"i64": "-9223372036854775809"}),
            Some(i64_ptr),
        ),
    ];
    for (name, text) in [
        ("ac02 i64 leading zeros 007", "007"),
        ("ac02 i64 plus sign +5", "+5"),
        ("ac02 i64 minus zero -0", "-0"),
        ("ac02 i64 leading space", " 5"),
        ("ac02 i64 exponent 1e3", "1e3"),
        ("ac02 i64 empty string", ""),
    ] {
        v.push(set_case(name, ARG0, json!({"i64": text}), Some(i64_ptr)));
    }
    v.push(set_case(
        "ac02 operand with two keys i64 and bool",
        ARG0,
        json!({"i64": "1", "bool": true}),
        Some(ARG0),
    ));
    v.push(set_case(
        "ac02 bool true accepted",
        ARG0,
        json!({"bool": true}),
        None,
    ));
    v.push(set_case(
        "ac02 bool string true",
        ARG0,
        json!({"bool": "true"}),
        Some(bool_ptr),
    ));
    v
}

/// AC-03: the `op` of the `lt` operation and of a terminator.
fn operation_cases() -> Vec<ShapeCase> {
    let op_ptr: &'static str = "/functions/0/blocks/1/ops/0/op";
    let ops: [(&'static str, &str); 17] = [
        ("ac03 op add accepted", "add"),
        ("ac03 op sub accepted", "sub"),
        ("ac03 op mul accepted", "mul"),
        ("ac03 op div accepted", "div"),
        ("ac03 op rem accepted", "rem"),
        ("ac03 op neg accepted", "neg"),
        ("ac03 op eq accepted", "eq"),
        ("ac03 op ne accepted", "ne"),
        ("ac03 op lt accepted", "lt"),
        ("ac03 op le accepted", "le"),
        ("ac03 op gt accepted", "gt"),
        ("ac03 op ge accepted", "ge"),
        ("ac03 op not accepted", "not"),
        ("ac03 op and accepted", "and"),
        ("ac03 op or accepted", "or"),
        ("ac03 op xor accepted", "xor"),
        ("ac03 op call accepted with callee", "call"),
    ];
    let mut v = Vec::new();
    for (name, op) in ops {
        let mut graph = example_graph();
        set_at(&mut graph, &format!("{OP}/op"), json!(op));
        if op == "call" {
            insert_at(&mut graph, OP, "callee", json!("minimum"));
        }
        v.push(ShapeCase {
            name,
            graph,
            pointer: None,
        });
    }
    for (name, op) in [
        ("ac03 op shl rejected", "shl"),
        ("ac03 op ADD rejected", "ADD"),
        ("ac03 op br rejected", "br"),
        ("ac03 op const rejected", "const"),
        ("ac03 op empty string rejected", ""),
    ] {
        v.push(set_case(name, &format!("{OP}/op"), json!(op), Some(op_ptr)));
    }
    v.push(remove_case("ac03 op key removed", &format!("{OP}/op"), OP));
    v.push(set_case(
        "ac03 terminator op return rejected",
        &format!("{TERM}/op"),
        json!("return"),
        Some("/functions/0/blocks/3/term/op"),
    ));
    v
}

/// AC-04: identifiers, fields, version, callee, condbr, operand and the accepted rows.
fn shape_cases() -> Vec<ShapeCase> {
    let long_id: String = "a".repeat(65);
    let mut v = vec![
        set_case(
            "ac04 function id 1sum",
            "/functions/0/id",
            json!("1sum"),
            Some("/functions/0/id"),
        ),
        set_case(
            "ac04 function id of 65 characters",
            "/functions/0/id",
            json!(long_id),
            Some("/functions/0/id"),
        ),
        set_case(
            "ac04 block id my-block",
            "/functions/0/blocks/0/id",
            json!("my-block"),
            Some("/functions/0/blocks/0/id"),
        ),
        set_case(
            "ac04 param id without percent",
            "/functions/0/params/0/id",
            json!("n"),
            Some("/functions/0/params/0/id"),
        ),
        set_case(
            "ac04 operand percent only",
            "/functions/0/blocks/2/ops/0/args/0",
            json!("%"),
            Some("/functions/0/blocks/2/ops/0/args/0"),
        ),
        set_case(
            "ac04 param type i32",
            "/functions/0/params/0/type",
            json!("i32"),
            Some("/functions/0/params/0/type"),
        ),
        insert_case(
            "ac04 top-level unknown field author",
            "",
            "author",
            json!("x"),
            "",
        ),
        insert_case(
            "ac04 block unknown field label",
            "/functions/0/blocks/0",
            "label",
            json!("x"),
            "/functions/0/blocks/0",
        ),
        remove_case(
            "ac04 function result removed",
            "/functions/0/result",
            "/functions/0",
        ),
        remove_case("ac04 top-level functions removed", "/functions", ""),
    ];
    for (name, value) in [
        ("ac04 version 0", json!(0)),
        ("ac04 version string 2", json!("2")),
        ("ac04 version 1.5", json!(1.5)),
        ("ac04 version 2^53", json!(9007199254740992_u64)),
        ("ac04 version 1e19", json!(1e19)),
    ] {
        let mut graph = example_graph();
        insert_at(&mut graph, "", "version", value);
        v.push(ShapeCase {
            name,
            graph,
            pointer: Some("/version"),
        });
    }
    for (name, value) in [
        ("ac04 version 1 accepted", json!(1)),
        ("ac04 version 7 accepted", json!(7)),
        ("ac04 version 1.0 accepted", json!(1.0)),
        ("ac04 version 2.0 accepted", json!(2.0)),
        ("ac04 version 2^53-1 accepted", json!(9007199254740991_u64)),
    ] {
        let mut graph = example_graph();
        insert_at(&mut graph, "", "version", value);
        v.push(ShapeCase {
            name,
            graph,
            pointer: None,
        });
    }
    v.push(ShapeCase {
        name: "ac04 version absent accepted",
        graph: example_graph(),
        pointer: None,
    });
    v.push(remove_case(
        "ac04 call without callee",
        "/functions/2/blocks/0/ops/0/callee",
        "/functions/2/blocks/0/ops/0",
    ));
    v.push(insert_case(
        "ac04 callee on lt op",
        OP,
        "callee",
        json!("sumTo"),
        OP,
    ));
    v.push(remove_case(
        "ac04 condbr without else",
        "/functions/0/blocks/1/term/else",
        "/functions/0/blocks/1/term",
    ));
    v
}

/// AC-04: valid by the schema, broken only for the validator of row 003.
fn not_schema_error_cases() -> Vec<ShapeCase> {
    let mut three_args = ShapeCase {
        name: "ac04 not a schema error: add with 3 args",
        graph: example_graph(),
        pointer: None,
    };
    three_args
        .graph
        .pointer_mut("/functions/0/blocks/2/ops/0/args")
        .and_then(Value::as_array_mut)
        .expect("args is an array")
        .push(json!("%n"));
    vec![
        set_case(
            "ac04 not a schema error: ret value never defined",
            &format!("{TERM}/value"),
            json!("%x"),
            None,
        ),
        set_case(
            "ac04 not a schema error: two blocks entry",
            "/functions/0/blocks/1/id",
            json!("entry"),
            None,
        ),
        set_case(
            "ac04 not a schema error: entry names no block",
            "/functions/0/entry",
            json!("start"),
            None,
        ),
        three_args,
        set_case(
            "ac04 not a schema error: lt op with type i64",
            &format!("{OP}/type"),
            json!("i64"),
            None,
        ),
    ]
}

/// Every row of the AC-02, AC-03 and AC-04 tables, with unique names.
pub fn graph_shape_cases() -> Vec<ShapeCase> {
    let mut all = operand_cases();
    all.extend(operation_cases());
    all.extend(shape_cases());
    all.extend(not_schema_error_cases());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_names_are_unique() {
        let cases = graph_shape_cases();
        let mut names: Vec<&str> = cases.iter().map(|c| c.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), cases.len());
    }
}
