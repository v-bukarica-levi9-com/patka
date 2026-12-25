//! Element IDs: the only builder of element-ID paths (Patterns "Element IDs").

/// The ID of a function: `f`.
pub fn function(f: &str) -> String {
    f.to_string()
}

/// The ID of a block: `f/b`.
pub fn block(f: &str, b: &str) -> String {
    format!("{f}/{b}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_id_is_the_name() {
        assert_eq!(function("main"), "main");
    }

    #[test]
    fn block_id_joins_with_slash() {
        assert_eq!(block("main", "entry"), "main/entry");
    }
}
