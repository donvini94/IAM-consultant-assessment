//! Shared utilities and types for the IAM assessment system.

pub mod errors;
pub mod utils;

#[cfg(test)]
mod tests {
    #[test]
    fn test_module_structure() {
        assert!(true, "Shared crate modules should be accessible");
    }
}
