//! Supply-chain checks on `deny.toml` (AC-06, THR-01, THR-02).
//! Each check is a pure function over a parsed table, so each "Breaks it"
//! case of the spec is unit-tested on a made-up table.

mod common;

use std::collections::BTreeSet;
use toml::Table;

/// The licence allowlist of A-08, plus MIT-0 (borrow-or-share, a dependency of jsonschema in model).
const ALLOWED_LICENSES: [&str; 9] = [
    "MIT",
    "MIT-0",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unicode-3.0",
    "Zlib",
];

const CRATES_IO_INDEX: &str = "https://github.com/rust-lang/crates.io-index";

fn section<'a>(t: &'a Table, name: &str) -> Result<&'a Table, String> {
    t.get(name)
        .and_then(|v| v.as_table())
        .ok_or_else(|| format!("missing [{name}]"))
}

fn str_setting<'a>(t: &'a Table, sec: &str, key: &str) -> Option<&'a str> {
    section(t, sec).ok()?.get(key)?.as_str()
}

fn check_sources(t: &Table) -> Result<(), String> {
    for key in ["unknown-git", "unknown-registry"] {
        if str_setting(t, "sources", key) != Some("deny") {
            return Err(format!("[sources] {key} must be \"deny\""));
        }
    }
    let allowed: Vec<&str> = section(t, "sources")?
        .get("allow-registry")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .ok_or("[sources] allow-registry missing")?;
    if allowed != [CRATES_IO_INDEX] {
        return Err(format!(
            "[sources] allow-registry must be only crates.io, got {allowed:?}"
        ));
    }
    if section(t, "sources")?.contains_key("allow-git") {
        return Err("[sources] allow-git must not be set".into());
    }
    Ok(())
}

fn check_licenses(t: &Table) -> Result<(), String> {
    let list = section(t, "licenses")?
        .get("allow")
        .and_then(|v| v.as_array())
        .ok_or("[licenses] allow missing")?;
    let got: Vec<&str> = list.iter().filter_map(|v| v.as_str()).collect();
    if got.len() != list.len() {
        return Err("[licenses] allow holds a non-string".into());
    }
    let got_set: BTreeSet<&str> = got.iter().copied().collect();
    let want: BTreeSet<&str> = ALLOWED_LICENSES.into_iter().collect();
    if got_set != want || got.len() != got_set.len() {
        return Err(format!(
            "[licenses] allow {got_set:?} differs from A-08 {want:?}"
        ));
    }
    Ok(())
}

fn check_advisories(t: &Table) -> Result<(), String> {
    let adv = section(t, "advisories")?;
    if str_setting(t, "advisories", "yanked") != Some("deny") {
        return Err("[advisories] yanked must be \"deny\"".into());
    }
    if adv
        .get("ignore")
        .and_then(|v| v.as_array())
        .is_some_and(|a| !a.is_empty())
        || (adv.contains_key("ignore") && !adv["ignore"].is_array())
    {
        return Err("[advisories] ignore must be empty".into());
    }
    // In cargo-deny schema version 2 a vulnerability always fails; a
    // `vulnerability` key (version 1) must not lower it.
    match adv.get("vulnerability").map(|v| v.as_str()) {
        None | Some(Some("deny")) => {}
        other => return Err(format!("[advisories] vulnerability lowered: {other:?}")),
    }
    if adv.get("version").and_then(|v| v.as_integer()) != Some(2)
        && !adv.contains_key("vulnerability")
    {
        return Err("[advisories] needs version = 2 (vulnerabilities always fail)".into());
    }
    Ok(())
}

fn check_bans(t: &Table) -> Result<(), String> {
    match str_setting(t, "bans", "multiple-versions") {
        Some("warn") => Ok(()),
        other => Err(format!(
            "[bans] multiple-versions must be exactly \"warn\", got {other:?}"
        )),
    }
}

fn check_all(t: &Table) -> Result<(), String> {
    check_sources(t)?;
    check_licenses(t)?;
    check_advisories(t)?;
    check_bans(t)
}

fn parse(s: &str) -> Table {
    s.parse().expect("test table parses")
}

#[test]
fn ac06_repo_deny_toml_passes_every_check() {
    let path = common::workspace_root().join("deny.toml");
    let text = std::fs::read_to_string(path).expect("deny.toml is readable");
    let t = parse(&text);
    assert_eq!(check_sources(&t), Ok(()));
    assert_eq!(check_licenses(&t), Ok(()));
    assert_eq!(check_advisories(&t), Ok(()));
    assert_eq!(check_bans(&t), Ok(()));
}

const GOOD: &str = r#"
[advisories]
version = 2
yanked = "deny"
ignore = []
[licenses]
allow = ["MIT","MIT-0","Apache-2.0","Apache-2.0 WITH LLVM-exception","BSD-2-Clause","BSD-3-Clause","ISC","Unicode-3.0","Zlib"]
[bans]
multiple-versions = "warn"
[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
"#;

fn good_with(from: &str, to: &str) -> Table {
    assert!(GOOD.contains(from), "fixture lacks {from}");
    parse(&GOOD.replace(from, to))
}

#[test]
fn ac06_good_table_passes() {
    assert_eq!(check_all(&parse(GOOD)), Ok(()));
}

#[test]
fn ac06_unknown_git_allow_fails() {
    assert!(
        check_sources(&good_with(
            "unknown-git = \"deny\"",
            "unknown-git = \"allow\""
        ))
        .is_err()
    );
}

#[test]
fn ac06_unknown_git_missing_fails() {
    assert!(check_sources(&good_with("unknown-git = \"deny\"\n", "")).is_err());
}

#[test]
fn ac06_unknown_registry_warn_fails() {
    let t = good_with("unknown-registry = \"deny\"", "unknown-registry = \"warn\"");
    assert!(check_sources(&t).is_err());
}

#[test]
fn ac06_extra_registry_fails() {
    let t = good_with(
        "crates.io-index\"]",
        "crates.io-index\", \"https://example.invalid/index\"]",
    );
    assert!(check_sources(&t).is_err());
}

#[test]
fn ac06_gpl_added_fails() {
    assert!(check_licenses(&good_with("\"Zlib\"]", "\"Zlib\",\"GPL-3.0\"]")).is_err());
}

#[test]
fn ac06_missing_license_fails() {
    assert!(check_licenses(&good_with("\"Zlib\"]", "]")).is_err());
}

#[test]
fn ac06_yanked_allow_fails() {
    assert!(check_advisories(&good_with("yanked = \"deny\"", "yanked = \"allow\"")).is_err());
}

#[test]
fn ac06_ignore_entry_fails() {
    let t = good_with("ignore = []", "ignore = [\"RUSTSEC-2020-0001\"]");
    assert!(check_advisories(&t).is_err());
}

#[test]
fn ac06_lowered_vulnerability_fails() {
    let t = good_with("ignore = []", "ignore = []\nvulnerability = \"warn\"");
    assert!(check_advisories(&t).is_err());
}

#[test]
fn ac06_multiple_versions_allow_fails() {
    assert!(
        check_bans(&good_with(
            "multiple-versions = \"warn\"",
            "multiple-versions = \"allow\""
        ))
        .is_err()
    );
    // AC-06: `deny` is the behaviour the spec replaced; only `warn` passes.
    assert!(
        check_bans(&good_with(
            "multiple-versions = \"warn\"",
            "multiple-versions = \"deny\""
        ))
        .is_err()
    );
}

#[test]
fn ac06_multiple_versions_missing_fails() {
    assert!(check_bans(&good_with("multiple-versions = \"warn\"\n", "")).is_err());
}
