//! The version constants reported by `--version`.

use serde::{Deserialize, Serialize};

pub const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GRAPH_SCHEMA_VERSION: &str = "0.1";
pub const SEMANTICS_VERSION: &str = "0.1";
pub const ABI_VERSION: &str = "0.1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub cli_version: String,
    pub graph_schema_version: String,
    pub semantics_version: String,
    pub abi_version: String,
}

impl VersionInfo {
    pub fn current() -> Self {
        VersionInfo {
            cli_version: CLI_VERSION.to_string(),
            graph_schema_version: GRAPH_SCHEMA_VERSION.to_string(),
            semantics_version: SEMANTICS_VERSION.to_string(),
            abi_version: ABI_VERSION.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_have_the_expected_values() {
        assert_eq!(CLI_VERSION, "0.1.0");
        assert_eq!(GRAPH_SCHEMA_VERSION, "0.1");
        assert_eq!(SEMANTICS_VERSION, "0.1");
        assert_eq!(ABI_VERSION, "0.1");
    }

    #[test]
    fn current_uses_the_constants() {
        let v = VersionInfo::current();
        assert_eq!(v.cli_version, CLI_VERSION);
        assert_eq!(v.abi_version, ABI_VERSION);
    }
}
