//! Repository-level checks: workspace layout, toolchain pin, lockfile (AC-01, AC-04).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod common;
use common::{is_exact_version, workspace_packages, workspace_root};

const CRATES: [&str; 11] = [
    "model", "validate", "render", "interp", "codegen", "contract", "testgen", "verify",
    "evidence", "agent", "cli",
];

#[test]
fn ac04_is_exact_version_examples() {
    assert!(is_exact_version("1.100.1"));
    assert!(!is_exact_version("stable"));
    assert!(!is_exact_version("1.NN"));
    assert!(!is_exact_version("nightly-2026-12-01"));
    assert!(!is_exact_version("1.100"));
    assert!(!is_exact_version("1.2.3.4"));
}

#[test]
fn ac01_workspace_members_are_the_eleven_crates() {
    let root = workspace_root();
    let packages = workspace_packages();
    let member_count = packages.len();
    let mut names: Vec<String> = packages
        .iter()
        .map(|p| {
            let name = p["name"].as_str().unwrap().to_string();
            let manifest = PathBuf::from(p["manifest_path"].as_str().unwrap());
            assert_eq!(manifest, root.join("crates").join(&name).join("Cargo.toml"));
            name
        })
        .collect();
    names.sort();
    let mut expected: Vec<String> = CRATES.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(names, expected);
    assert_eq!(member_count, 11);
}

#[test]
fn ac01_ac04_workspace_builds_locked_and_lockfile_unchanged() {
    let root = workspace_root();
    let lock = root.join("Cargo.lock");
    let before = fs::read(&lock).expect("Cargo.lock exists");
    let dir = std::env::temp_dir().join(format!("alg-repo-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let out = Command::new(env!("CARGO"))
        .args([
            "build",
            "--locked",
            "--workspace",
            "--offline",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&dir)
        .output()
        .unwrap();
    let after = fs::read(&lock).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(before, after, "Cargo.lock changed");
}

#[test]
fn ac04_toolchain_is_pinned_with_components() {
    let root = workspace_root();
    let text = fs::read_to_string(root.join("rust-toolchain.toml")).unwrap();
    let v: toml::Table = text.parse().unwrap();
    let tc = v["toolchain"].as_table().unwrap();
    assert!(is_exact_version(tc["channel"].as_str().unwrap()));
    let comps: Vec<&str> = tc["components"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    assert!(comps.contains(&"rustfmt") && comps.contains(&"clippy"));
    assert!(root.join("Cargo.lock").is_file());
}

/// AC-04, THR-02: plain `cargo test` writes a missing Cargo.lock, so the file
/// existing proves nothing; git must track it.
#[test]
fn ac04_lockfile_is_tracked_by_git() {
    let out = Command::new("git")
        .args(["ls-files", "--error-unmatch", "Cargo.lock"])
        .current_dir(workspace_root())
        .output()
        .expect("git is needed to check that Cargo.lock is tracked, but it could not be run");
    assert!(
        out.status.success(),
        "Cargo.lock is not tracked by git: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ac16_cli_builds_binary_alg_and_readme_names_it() {
    let root = workspace_root();
    let text = fs::read_to_string(root.join("crates/cli/Cargo.toml")).unwrap();
    let v: toml::Table = text.parse().unwrap();
    let bins = v["bin"].as_array().unwrap();
    assert!(bins.iter().any(|b| b["name"].as_str() == Some("alg")));
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("`alg`"));
    assert!(readme.contains("cargo run -p cli -- --version"));
}
