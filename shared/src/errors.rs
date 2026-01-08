//! Common error types for the IAM assessment system.

use thiserror::Error;

/// Application-level errors.
#[derive(Error, Debug)]
pub enum AppError {
    /// Database operation failed.
    #[error("Database error: {source}")]
    Database {
        #[from]
        source: sqlx::Error,
    },

    /// Requested resource was not found.
    #[error("Not found: {0}")]
    NotFound(String),

    /// Invalid input or request.
    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    /// Resource already exists (conflict).
    #[error("Conflict: {0}")]
    Conflict(String),
}

impl AppError {
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn invalid(msg: impl Into<String>) -> Self {
        Self::InvalidRequest(msg.into())
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_found_error() {
        let error = AppError::not_found("User not found");
        assert!(matches!(error, AppError::NotFound(_)));
        let error_msg = format!("{}", error);
        assert_eq!(error_msg, "Not found: User not found");
    }

    #[test]
    fn test_invalid_error() {
        let error = AppError::invalid("Invalid username format");
        assert!(matches!(error, AppError::InvalidRequest(_)));
        let error_msg = format!("{}", error);
        assert_eq!(error_msg, "Invalid request: Invalid username format");
    }

    #[test]
    fn test_conflict_error() {
        let error = AppError::conflict("Username already exists");
        assert!(matches!(error, AppError::Conflict(_)));
        let error_msg = format!("{}", error);
        assert_eq!(error_msg, "Conflict: Username already exists");
    }

    #[test]
    fn test_error_with_string_slice() {
        let msg = "test error";
        let error = AppError::not_found(msg);
        let error_msg = format!("{}", error);
        assert_eq!(error_msg, "Not found: test error");
    }

    #[test]
    fn test_error_with_string() {
        let msg = String::from("test error");
        let error = AppError::not_found(msg);
        let error_msg = format!("{}", error);
        assert_eq!(error_msg, "Not found: test error");
    }
}
