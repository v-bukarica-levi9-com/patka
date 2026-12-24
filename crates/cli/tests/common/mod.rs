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

/// True for exactly `X.Y.Z` with decimal digits only.
pub fn is_exact_version(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// The packages of the workspace members, from `cargo metadata --no-deps --locked`.
pub fn workspace_packages() -> Vec<serde_json::Value> {
    let out = std::process::Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--locked",
            "--manifest-path",
        ])
        .arg(workspace_root().join("Cargo.toml"))
        .output()
        .expect("run cargo metadata");
    assert!(
        out.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("cargo metadata output is JSON");
    let ids: Vec<&str> = meta["workspace_members"]
        .as_array()
        .expect("workspace_members")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    meta["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .filter(|p| ids.contains(&p["id"].as_str().expect("package id")))
        .cloned()
        .collect()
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

/// Run the built `alg` binary with the arguments.
pub fn run_alg(args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_alg"))
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("cannot run alg: {e}"))
}

/// AC-08: stdout is exactly one JSON object, one `\n`, then nothing; it validates against the
/// envelope schema. Returns the object.
pub fn assert_one_object(stdout: &[u8]) -> serde_json::Value {
    assert_eq!(
        stdout.first(),
        Some(&b'{'),
        "the first byte of stdout must be `{{`: no whitespace or log text before the object"
    );
    assert!(
        stdout.ends_with(b"}\n"),
        "the last two bytes of stdout must be `}}` and `\\n`"
    );
    let mut stream = serde_json::Deserializer::from_slice(stdout).into_iter::<serde_json::Value>();
    let value = stream
        .next()
        .expect("stdout is empty")
        .unwrap_or_else(|e| panic!("stdout is not JSON: {e}"));
    let end = stream.byte_offset();
    assert_eq!(
        &stdout[end..],
        b"\n",
        "exactly one newline must follow the object"
    );
    assert!(value.is_object(), "the value is not an object");
    let schema = envelope_schema();
    let errors: Vec<String> = schema.iter_errors(&value).map(|e| e.to_string()).collect();
    assert!(errors.is_empty(), "envelope schema errors: {errors:?}");
    value
}
