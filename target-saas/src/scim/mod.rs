//! SCIM 2.0 protocol implementation.
//!
//! ## About SCIM
//!
//! SCIM (System for Cross-domain Identity Management) is an open standard
//! protocol for automating user provisioning across different systems.
//!
//! ### Key Components:
//!
//! - **Resources**: Users, Groups, etc.
//! - **Operations**: POST, GET, PUT, PATCH, DELETE
//! - **Discovery**: ServiceProviderConfig, Schemas, ResourceTypes
//! - **Schema URNs**: `urn:ietf:params:scim:schemas:core:2.0:User`
//! - **Metadata**: Server-managed `meta` field
//! - **PATCH**: Partial updates with add/replace/remove operations
//!
//! ### RFCs:
//! - RFC 7643: SCIM Core Schema
//! - RFC 7644: SCIM Protocol

pub mod error;
pub mod schemas;

pub use error::ScimError;
pub use schemas::{ResourceType, Schema, ServiceProviderConfig};
