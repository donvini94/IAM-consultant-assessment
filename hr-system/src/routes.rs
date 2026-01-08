//! Route configuration for the HR system API.

use crate::handlers::{self, ApiDoc};
use axum::{Router, routing::get};
use sqlx::{Pool, Sqlite};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// Create the application router with all routes configured.
pub fn create_routes(pool: Pool<Sqlite>) -> Router {
    Router::new()
        .route("/health", get(handlers::health_check))
        .route("/api/v1/employees", get(handlers::list_employees))
        .route("/api/v1/employees/{id}", get(handlers::get_employee))
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(pool)
}
