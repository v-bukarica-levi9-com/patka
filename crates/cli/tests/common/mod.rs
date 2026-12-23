#![allow(dead_code)]
//! Helpers shared by the CLI integration tests. Each test file compiles this module.

use std::path::{Path, PathBuf};

use jsonschema::Validator;

/// The repository root.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn compile(relative: &str) -> Validator {
    let path = workspace_root().join(relative);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{relative}: {e}"));
    let schema: serde_json::Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{relative}: {e}"));
    jsonschema::draft202012::new(&schema).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

/// The compiled envelope schema `schemas/cli-output-0.1.schema.json`.
pub fn envelope_schema() -> Validator {
    compile("schemas/cli-output-0.1.schema.json")
}

/// The compiled result schema `schemas/cli/version-0.1.schema.json`.
pub fn version_result_schema() -> Validator {
    compile("schemas/cli/version-0.1.schema.json")
}
