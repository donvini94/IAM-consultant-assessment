//! HTTP handlers for the SCIM 2.0 API.

use crate::db;
use crate::models::{ScimListResponse, ScimPatchOp, ScimUser};
use crate::scim::{ResourceType, Schema, ScimError, ServiceProviderConfig};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use sqlx::{Pool, Sqlite};

/// Health check endpoint.
pub async fn health_check() -> StatusCode {
    StatusCode::OK
}

/// Get Service Provider Configuration.
pub async fn get_service_provider_config() -> Json<ServiceProviderConfig> {
    Json(ServiceProviderConfig::default_config())
}

/// Get Schemas.
pub async fn get_schemas() -> Json<Vec<Schema>> {
    Json(vec![Schema::user_schema()])
}

/// Get Resource Types.
pub async fn get_resource_types() -> Json<Vec<ResourceType>> {
    Json(vec![ResourceType::user_resource_type()])
}

/// List all users.
pub async fn list_users(
    State(pool): State<Pool<Sqlite>>,
) -> Result<Json<ScimListResponse>, ScimError> {
    let users = db::list_users(&pool)
        .await
        .map_err(|_| ScimError::internal_error("Failed to fetch users"))?;

    let scim_users: Vec<ScimUser> = users
        .into_iter()
        .map(|u| u.to_scim_user(format!("http://localhost:3001/scim/v2/Users/{}", u.id)))
        .collect();

    let total = scim_users.len();

    Ok(Json(ScimListResponse {
        schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
        total_results: total,
        items_per_page: total,
        start_index: 1,
        resources: scim_users,
    }))
}

/// Get a single user by ID.
pub async fn get_user(
    State(pool): State<Pool<Sqlite>>,
    Path(id): Path<String>,
) -> Result<Json<ScimUser>, ScimError> {
    let user = db::get_user(&pool, &id)
        .await
        .map_err(|_| ScimError::internal_error("Failed to fetch user"))?
        .ok_or_else(|| ScimError::not_found(format!("User {} not found", id)))?;

    let location = format!("http://localhost:3001/scim/v2/Users/{}", id);
    Ok(Json(user.to_scim_user(location)))
}

/// Create a new user.
pub async fn create_user(
    State(pool): State<Pool<Sqlite>>,
    Json(mut user): Json<ScimUser>,
) -> Result<(StatusCode, HeaderMap, Json<ScimUser>), ScimError> {
    // Validate userName is present
    if user.user_name.is_empty() {
        return Err(ScimError::bad_request("userName is required and cannot be empty"));
    }

    // Check for duplicate userName
    if db::username_exists(&pool, &user.user_name, None)
        .await
        .map_err(|_| ScimError::internal_error("Failed to check username"))?
    {
        return Err(ScimError::conflict(format!(
            "userName '{}' already exists",
            user.user_name
        )));
    }

    // Ensure schemas are set
    if user.schemas.is_empty() {
        user.schemas = vec!["urn:ietf:params:scim:schemas:core:2.0:User".to_string()];
    }

    let created = db::create_user(&pool, &user)
        .await
        .map_err(|e| ScimError::internal_error(format!("Failed to create user: {}", e)))?;

    let location = format!("http://localhost:3001/scim/v2/Users/{}", created.id);
    let scim_user = created.to_scim_user(location.clone());

    let mut headers = HeaderMap::new();
    headers.insert("Location", location.parse().unwrap());

    Ok((StatusCode::CREATED, headers, Json(scim_user)))
}

/// Update a user (full replace).
pub async fn update_user(
    State(pool): State<Pool<Sqlite>>,
    Path(id): Path<String>,
    Json(mut user): Json<ScimUser>,
) -> Result<Json<ScimUser>, ScimError> {
    // Check if user exists
    let existing = db::get_user(&pool, &id)
        .await
        .map_err(|_| ScimError::internal_error("Failed to fetch user"))?
        .ok_or_else(|| ScimError::not_found(format!("User {} not found", id)))?;

    // Validate userName is present
    if user.user_name.is_empty() {
        return Err(ScimError::bad_request("userName is required and cannot be empty"));
    }

    // Check for duplicate userName (excluding current user)
    if user.user_name != existing.user_name
        && db::username_exists(&pool, &user.user_name, Some(&id))
            .await
            .map_err(|_| ScimError::internal_error("Failed to check username"))?
    {
        return Err(ScimError::conflict(format!(
            "userName '{}' already exists",
            user.user_name
        )));
    }

    // Ensure schemas are set
    if user.schemas.is_empty() {
        user.schemas = vec!["urn:ietf:params:scim:schemas:core:2.0:User".to_string()];
    }

    let updated = db::update_user(&pool, &id, &user)
        .await
        .map_err(|e| ScimError::internal_error(format!("Failed to update user: {}", e)))?;

    let location = format!("http://localhost:3001/scim/v2/Users/{}", id);
    Ok(Json(updated.to_scim_user(location)))
}

/// Patch a user (partial update).
pub async fn patch_user(
    State(pool): State<Pool<Sqlite>>,
    Path(id): Path<String>,
    Json(patch): Json<ScimPatchOp>,
) -> Result<Json<ScimUser>, ScimError> {
    // Check if user exists
    db::get_user(&pool, &id)
        .await
        .map_err(|_| ScimError::internal_error("Failed to fetch user"))?
        .ok_or_else(|| ScimError::not_found(format!("User {} not found", id)))?;

    // Process patch operations
    for op in patch.operations {
        let path = op.path.as_deref().unwrap_or("");
        let value = op.value.as_ref().and_then(|v| v.as_str()).map(String::from);

        match op.op.as_str() {
            "replace" | "add" => {
                db::patch_user_field(&pool, &id, path, value)
                    .await
                    .map_err(|e| ScimError::internal_error(format!("Failed to patch user: {}", e)))?;
            }
            "remove" => {
                db::patch_user_field(&pool, &id, path, None)
                    .await
                    .map_err(|e| ScimError::internal_error(format!("Failed to patch user: {}", e)))?;
            }
            _ => {
                return Err(ScimError::bad_request(format!("Unsupported operation: {}", op.op)));
            }
        }
    }

    // Fetch and return updated user
    let updated = db::get_user(&pool, &id)
        .await
        .map_err(|_| ScimError::internal_error("Failed to fetch updated user"))?
        .ok_or_else(|| ScimError::not_found(format!("User {} not found", id)))?;

    let location = format!("http://localhost:3001/scim/v2/Users/{}", id);
    Ok(Json(updated.to_scim_user(location)))
}

/// Delete a user.
pub async fn delete_user(
    State(pool): State<Pool<Sqlite>>,
    Path(id): Path<String>,
) -> Result<StatusCode, ScimError> {
    // Check if user exists
    db::get_user(&pool, &id)
        .await
        .map_err(|_| ScimError::internal_error("Failed to fetch user"))?
        .ok_or_else(|| ScimError::not_found(format!("User {} not found", id)))?;

    db::delete_user(&pool, &id)
        .await
        .map_err(|e| ScimError::internal_error(format!("Failed to delete user: {}", e)))?;

    Ok(StatusCode::NO_CONTENT)
}
