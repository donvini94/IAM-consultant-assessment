//! HTTP handlers for the HR system API.

use crate::db;
use crate::models::{EmployeeListResponse, EmployeeQuery};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use sqlx::{Pool, Sqlite};
use utoipa::OpenApi;

/// List employees with pagination and optional filters.
#[utoipa::path(
    get,
    path = "/api/v1/employees",
    params(
        ("limit" = Option<u32>, Query, description = "Maximum number of results (max: 500, default: 50)"),
        ("offset" = Option<u32>, Query, description = "Number of results to skip (default: 0)"),
        ("department" = Option<String>, Query, description = "Filter by department"),
        ("status" = Option<String>, Query, description = "Filter by employment status"),
    ),
    responses(
        (status = 200, description = "List of employees", body = EmployeeListResponse),
    ),
    tag = "employees"
)]
pub async fn list_employees(
    State(pool): State<Pool<Sqlite>>,
    Query(query): Query<EmployeeQuery>,
) -> Result<Json<EmployeeListResponse>, StatusCode> {
    let limit = query.limit.unwrap_or(50).min(500);
    let offset = query.offset.unwrap_or(0);

    let department = query.department.as_deref();
    let status = query.status.as_deref();

    let total = db::get_employee_count(&pool, department, status)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let employees = db::list_employees(&pool, limit, offset, department, status)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let count = employees.len();

    Ok(Json(EmployeeListResponse {
        total,
        count,
        offset,
        limit,
        employees,
    }))
}

/// Get a single employee by ID.
#[utoipa::path(
    get,
    path = "/api/v1/employees/{id}",
    params(
        ("id" = String, Path, description = "Employee ID (e.g., EMP00001)"),
    ),
    responses(
        (status = 200, description = "Employee found", body = crate::models::Employee),
        (status = 404, description = "Employee not found"),
    ),
    tag = "employees"
)]
pub async fn get_employee(
    State(pool): State<Pool<Sqlite>>,
    Path(id): Path<String>,
) -> Result<Json<crate::models::Employee>, StatusCode> {
    let employee = db::get_employee(&pool, &id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match employee {
        Some(emp) => Ok(Json(emp)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

/// Health check endpoint.
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service is healthy"),
    ),
    tag = "health"
)]
pub async fn health_check() -> StatusCode {
    StatusCode::OK
}

/// OpenAPI documentation definition.
#[derive(OpenApi)]
#[openapi(
    paths(
        list_employees,
        get_employee,
        health_check,
    ),
    components(
        schemas(
            crate::models::Employee,
            crate::models::EmployeeQuery,
            crate::models::EmployeeListResponse,
        )
    ),
    tags(
        (name = "employees", description = "Employee management endpoints"),
        (name = "health", description = "Health check endpoints"),
    ),
    info(
        title = "HR System API",
        version = "1.0.0",
        description = "Authoritative source for employee data in the IAM assessment system. \
                      This API provides read-only access to employee records with pagination \
                      and filtering capabilities.",
    )
)]
pub struct ApiDoc;
