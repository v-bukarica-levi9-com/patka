mod common;

use common::graph_cases::graph_shape_cases;

#[test]
fn ac01_b_example_graph_is_valid_by_the_schema() {
    assert!(common::graph_schema().is_valid(&common::example_graph()));
}

#[test]
fn ac02_ac03_ac04_schema_file_accepts_and_rejects_every_case() {
    let schema = common::graph_schema();
    for case in graph_shape_cases() {
        assert_eq!(
            schema.is_valid(&case.graph),
            case.pointer.is_none(),
            "{}",
            case.name
        );
        if let Some(pointer) = case.pointer {
            let paths: Vec<String> = schema
                .iter_errors(&case.graph)
                .map(|e| e.instance_path().to_string())
                .collect();
            assert!(
                paths.iter().any(|p| p == pointer),
                "{}: expected {pointer:?}, got {paths:?}",
                case.name
            );
        }
    }
}
