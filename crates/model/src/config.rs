//! Input limits (config `[limits]`, system spec section 10.1).

/// Limits applied to untrusted input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Largest input in bytes (graph, contract, proposal, agent reply).
    pub max_input_bytes: u64,
    /// Largest test set in bytes.
    pub max_input_bytes_test_set: u64,
    /// Most functions in a graph.
    pub max_functions: usize,
    /// Most blocks in a function.
    pub max_blocks: usize,
    /// Most ops in a block.
    pub max_ops: usize,
    /// Most params in a function or a block.
    pub max_params: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_input_bytes: 1_048_576,
            max_input_bytes_test_set: 16_777_216,
            max_functions: 256,
            max_blocks: 256,
            max_ops: 1024,
            max_params: 16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // AC-07, AC-08, NFR-02
    #[test]
    fn defaults_match_the_spec() {
        let l = Limits::default();
        assert_eq!(l.max_input_bytes, 1_048_576);
        assert_eq!(l.max_input_bytes_test_set, 16_777_216);
        assert_eq!(l.max_functions, 256);
        assert_eq!(l.max_blocks, 256);
        assert_eq!(l.max_ops, 1024);
        assert_eq!(l.max_params, 16);
    }
}
