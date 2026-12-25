mod common;

use serde_json::json;

#[test]
fn ac01_a_example_file_equals_the_specification_block() {
    assert_eq!(common::example_graph(), common::md_example_graph());
}

#[test]
fn set_at_replaces_a_nested_value() {
    let mut v = json!({"a": [{"b": 1}]});
    common::set_at(&mut v, "/a/0/b", json!("x"));
    assert_eq!(v, json!({"a": [{"b": "x"}]}));
}

#[test]
#[should_panic(expected = "/a/5")]
fn set_at_panics_with_the_pointer() {
    common::set_at(&mut json!({"a": []}), "/a/5", json!(1));
}

#[test]
fn remove_at_removes_member_and_item() {
    let mut v = json!({"a": [1, 2, 3], "b": {"c": 1, "d": 2}});
    common::remove_at(&mut v, "/a/1");
    common::remove_at(&mut v, "/b/c");
    assert_eq!(v, json!({"a": [1, 3], "b": {"d": 2}}));
}

#[test]
#[should_panic(expected = "/b/zz")]
fn remove_at_panics_with_the_pointer() {
    common::remove_at(&mut json!({"b": {}}), "/b/zz");
}
