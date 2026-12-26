mod common;

use model::graph::{Graph, OpKind, Operand};
use serde_json::json;

#[test]
fn ac01_d_example_round_trips_and_version_stays_absent() {
    let value = common::example_graph();
    let graph: Graph = serde_json::from_value(value.clone()).expect("the example parses");
    assert_eq!(graph.version, None);
    assert_eq!(graph.graph_version(), 1);
    assert_eq!(serde_json::to_value(&graph).unwrap(), value);
}

#[test]
fn ac02_i64_extremes_round_trip() {
    for text in ["-9223372036854775808", "9223372036854775807", "0", "-5"] {
        let v = json!({ "i64": text });
        let op: Operand = serde_json::from_value(v.clone()).expect(text);
        assert_eq!(serde_json::to_value(&op).unwrap(), v);
    }
}

#[test]
fn ac02_i64_rejects_numbers_and_non_canonical_text() {
    for v in [
        json!({"i64": 1}),
        json!({"i64": "+1"}),
        json!({"i64": "01"}),
        json!({"i64": "-0"}),
        json!({"i64": "9223372036854775808"}),
        json!({"i64": ""}),
    ] {
        assert!(serde_json::from_value::<Operand>(v.clone()).is_err(), "{v}");
    }
}

#[test]
fn operands_bool_and_value() {
    let b: Operand = serde_json::from_value(json!({"bool": true})).unwrap();
    assert_eq!(serde_json::to_value(&b).unwrap(), json!({"bool": true}));
    let v: Operand = serde_json::from_value(json!("%x")).unwrap();
    assert_eq!(v, Operand::Value("%x".into()));
}

#[test]
fn ac01_unknown_field_is_rejected() {
    let mut v = common::example_graph();
    v.as_object_mut()
        .unwrap()
        .insert("author".into(), json!("x"));
    assert!(serde_json::from_value::<Graph>(v).is_err());
}

#[test]
fn ac02_opkind_all_has_the_17_names_in_order() {
    let names: Vec<&str> = OpKind::ALL.iter().map(|k| k.name()).collect();
    assert_eq!(
        names,
        [
            "add", "sub", "mul", "div", "rem", "neg", "eq", "ne", "lt", "le", "gt", "ge", "not",
            "and", "or", "xor", "call"
        ]
    );
    for k in OpKind::ALL {
        assert_eq!(serde_json::to_value(k).unwrap(), json!(k.name()));
    }
}

#[test]
fn ac04_version_reads_integer_valued_numbers() {
    let mut value = common::example_graph();
    value["version"] = json!(1.0);
    let graph: Graph = serde_json::from_value(value).expect("1.0 parses");
    assert_eq!(graph.version, Some(1));
    assert_eq!(
        serde_json::to_value(&graph).unwrap()["version"].to_string(),
        "1"
    );
}

#[test]
fn ac04_version_rejects_other_numbers_and_types() {
    for bad in [
        json!(1.5),
        json!(0),
        json!(-1),
        json!("2"),
        json!(1e19),
        json!(null),
    ] {
        let mut value = common::example_graph();
        value["version"] = bad.clone();
        assert!(serde_json::from_value::<Graph>(value).is_err(), "{bad}");
    }
}
