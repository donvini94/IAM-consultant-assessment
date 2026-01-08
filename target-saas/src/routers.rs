//! Route configuration for the SCIM 2.0 API.

use crate::handlers;
use axum::{routing::get, Router};
use sqlx::{Pool, Sqlite};

/// Create the application router with all SCIM routes configured.
pub fn create_routes(pool: Pool<Sqlite>) -> Router {
    Router::new()
        // Health check
        .route("/health", get(handlers::health_check))
        // Discovery endpoints
        .route(
            "/scim/v2/ServiceProviderConfig",
            get(handlers::get_service_provider_config),
        )
        .route("/scim/v2/Schemas", get(handlers::get_schemas))
        .route("/scim/v2/ResourceTypes", get(handlers::get_resource_types))
        // User CRUD endpoints
        .route("/scim/v2/Users", get(handlers::list_users).post(handlers::create_user))
        .route(
            "/scim/v2/Users/{id}",
            get(handlers::get_user)
                .put(handlers::update_user)
                .patch(handlers::patch_user)
                .delete(handlers::delete_user),
        )
        .with_state(pool)
}
