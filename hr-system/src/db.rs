//! Database operations for the HR system.
//!
//! Uses file-based SQLite database that persists between restarts.

use crate::models::Employee;
use sqlx::{Pool, Sqlite, SqlitePool};

/// Initialize the file-based SQLite database and create tables.
pub async fn init_db() -> Result<Pool<Sqlite>, sqlx::Error> {
    let pool = SqlitePool::connect("sqlite://hr-system.db?mode=rwc").await?;

    // Create employees table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS employees (
            employee_id TEXT PRIMARY KEY,
            username TEXT NOT NULL UNIQUE,
            email TEXT NOT NULL UNIQUE,
            first_name TEXT NOT NULL,
            last_name TEXT NOT NULL,
            department TEXT NOT NULL,
            job_title TEXT NOT NULL,
            manager_id TEXT,
            status TEXT NOT NULL,
            hire_date TEXT NOT NULL,
            termination_date TEXT,
            location TEXT NOT NULL,
            cost_center TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

/// Insert a single employee into the database.
pub async fn insert_employee(pool: &Pool<Sqlite>, employee: &Employee) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO employees (
            employee_id, username, email, first_name, last_name,
            department, job_title, manager_id, status, hire_date,
            termination_date, location, cost_center
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&employee.employee_id)
    .bind(&employee.username)
    .bind(&employee.email)
    .bind(&employee.first_name)
    .bind(&employee.last_name)
    .bind(&employee.department)
    .bind(&employee.job_title)
    .bind(&employee.manager_id)
    .bind(&employee.status)
    .bind(&employee.hire_date)
    .bind(&employee.termination_date)
    .bind(&employee.location)
    .bind(&employee.cost_center)
    .execute(pool)
    .await?;

    Ok(())
}

/// Get total count of employees with optional filters.
pub async fn get_employee_count(
    pool: &Pool<Sqlite>,
    department: Option<&str>,
    status: Option<&str>,
) -> Result<i64, sqlx::Error> {
    let mut query = String::from("SELECT COUNT(*) as count FROM employees WHERE 1=1");

    if department.is_some() {
        query.push_str(" AND department = ?");
    }
    if status.is_some() {
        query.push_str(" AND status = ?");
    }

    let mut query_builder = sqlx::query_scalar::<_, i64>(&query);

    if let Some(dept) = department {
        query_builder = query_builder.bind(dept);
    }
    if let Some(stat) = status {
        query_builder = query_builder.bind(stat);
    }

    query_builder.fetch_one(pool).await
}

/// List employees with pagination and optional filters.
pub async fn list_employees(
    pool: &Pool<Sqlite>,
    limit: u32,
    offset: u32,
    department: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<Employee>, sqlx::Error> {
    let mut query = String::from(
        "SELECT employee_id, username, email, first_name, last_name, \
         department, job_title, manager_id, status, hire_date, \
         termination_date, location, cost_center FROM employees WHERE 1=1",
    );

    if department.is_some() {
        query.push_str(" AND department = ?");
    }
    if status.is_some() {
        query.push_str(" AND status = ?");
    }

    query.push_str(" ORDER BY employee_id LIMIT ? OFFSET ?");

    let mut query_builder = sqlx::query_as::<_, Employee>(&query);

    if let Some(dept) = department {
        query_builder = query_builder.bind(dept);
    }
    if let Some(stat) = status {
        query_builder = query_builder.bind(stat);
    }

    query_builder
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
}

/// Get a single employee by ID.
pub async fn get_employee(
    pool: &Pool<Sqlite>,
    employee_id: &str,
) -> Result<Option<Employee>, sqlx::Error> {
    sqlx::query_as::<_, Employee>(
        "SELECT employee_id, username, email, first_name, last_name, \
         department, job_title, manager_id, status, hire_date, \
         termination_date, location, cost_center FROM employees WHERE employee_id = ?",
    )
    .bind(employee_id)
    .fetch_optional(pool)
    .await
}
