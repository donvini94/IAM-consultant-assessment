//! Database operations for the target SaaS SCIM system.
//!
//! Uses in-memory SQLite database that resets on each restart.

use crate::models::{DbUser, ScimUser};
use chrono::Utc;
use sqlx::{Pool, Sqlite, SqlitePool};
use uuid::Uuid;

/// Initialize the in-memory SQLite database and create tables.
pub async fn init_db() -> Result<Pool<Sqlite>, sqlx::Error> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;

    // Create users table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            external_id TEXT,
            user_name TEXT NOT NULL UNIQUE,
            given_name TEXT,
            family_name TEXT,
            formatted_name TEXT,
            display_name TEXT,
            email TEXT,
            email_primary INTEGER,
            title TEXT,
            department TEXT,
            active INTEGER NOT NULL DEFAULT 1,
            created TEXT NOT NULL,
            last_modified TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

/// Create a new user.
pub async fn create_user(pool: &Pool<Sqlite>, user: &ScimUser) -> Result<DbUser, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    let (given_name, family_name, formatted_name) = if let Some(name) = &user.name {
        (
            name.given_name.clone(),
            name.family_name.clone(),
            name.formatted.clone(),
        )
    } else {
        (None, None, None)
    };

    let (email, email_primary) = if let Some(first_email) = user.emails.first() {
        (Some(first_email.value.clone()), Some(first_email.primary))
    } else {
        (None, None)
    };

    sqlx::query(
        r#"
        INSERT INTO users (
            id, external_id, user_name, given_name, family_name, formatted_name,
            display_name, email, email_primary, title, department, active,
            created, last_modified
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&user.external_id)
    .bind(&user.user_name)
    .bind(&given_name)
    .bind(&family_name)
    .bind(&formatted_name)
    .bind(&user.display_name)
    .bind(&email)
    .bind(email_primary.map(|p| if p { 1 } else { 0 }))
    .bind(&user.title)
    .bind(&user.department)
    .bind(if user.active { 1 } else { 0 })
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    get_user(pool, &id).await?.ok_or_else(|| sqlx::Error::RowNotFound)
}

/// Get a user by ID.
pub async fn get_user(pool: &Pool<Sqlite>, id: &str) -> Result<Option<DbUser>, sqlx::Error> {
    sqlx::query_as::<_, DbUser>(
        r#"
        SELECT id, external_id, user_name, given_name, family_name, formatted_name,
               display_name, email, email_primary, title, department, active,
               created, last_modified
        FROM users WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Check if a username already exists (for uniqueness checking).
pub async fn username_exists(pool: &Pool<Sqlite>, user_name: &str, exclude_id: Option<&str>) -> Result<bool, sqlx::Error> {
    let count: i64 = if let Some(id) = exclude_id {
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE user_name = ? AND id != ?")
            .bind(user_name)
            .bind(id)
            .fetch_one(pool)
            .await?
    } else {
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE user_name = ?")
            .bind(user_name)
            .fetch_one(pool)
            .await?
    };
    Ok(count > 0)
}

/// List all users.
pub async fn list_users(pool: &Pool<Sqlite>) -> Result<Vec<DbUser>, sqlx::Error> {
    sqlx::query_as::<_, DbUser>(
        r#"
        SELECT id, external_id, user_name, given_name, family_name, formatted_name,
               display_name, email, email_primary, title, department, active,
               created, last_modified
        FROM users ORDER BY user_name
        "#,
    )
    .fetch_all(pool)
    .await
}

/// Update a user (full replace).
pub async fn update_user(pool: &Pool<Sqlite>, id: &str, user: &ScimUser) -> Result<DbUser, sqlx::Error> {
    let now = Utc::now().to_rfc3339();

    let (given_name, family_name, formatted_name) = if let Some(name) = &user.name {
        (
            name.given_name.clone(),
            name.family_name.clone(),
            name.formatted.clone(),
        )
    } else {
        (None, None, None)
    };

    let (email, email_primary) = if let Some(first_email) = user.emails.first() {
        (Some(first_email.value.clone()), Some(first_email.primary))
    } else {
        (None, None)
    };

    sqlx::query(
        r#"
        UPDATE users SET
            external_id = ?, user_name = ?, given_name = ?, family_name = ?,
            formatted_name = ?, display_name = ?, email = ?, email_primary = ?,
            title = ?, department = ?, active = ?, last_modified = ?
        WHERE id = ?
        "#,
    )
    .bind(&user.external_id)
    .bind(&user.user_name)
    .bind(&given_name)
    .bind(&family_name)
    .bind(&formatted_name)
    .bind(&user.display_name)
    .bind(&email)
    .bind(email_primary.map(|p| if p { 1 } else { 0 }))
    .bind(&user.title)
    .bind(&user.department)
    .bind(if user.active { 1 } else { 0 })
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;

    get_user(pool, id).await?.ok_or_else(|| sqlx::Error::RowNotFound)
}

/// Delete a user.
pub async fn delete_user(pool: &Pool<Sqlite>, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Patch a user (partial update).
pub async fn patch_user_field(
    pool: &Pool<Sqlite>,
    id: &str,
    field: &str,
    value: Option<String>,
) -> Result<(), sqlx::Error> {
    let now = Utc::now().to_rfc3339();

    let query = match field {
        "active" => {
            let active_val = value.and_then(|v| v.parse::<bool>().ok()).unwrap_or(false);
            sqlx::query("UPDATE users SET active = ?, last_modified = ? WHERE id = ?")
                .bind(if active_val { 1 } else { 0 })
                .bind(&now)
                .bind(id)
        }
        "title" => sqlx::query("UPDATE users SET title = ?, last_modified = ? WHERE id = ?")
            .bind(value)
            .bind(&now)
            .bind(id),
        "department" => sqlx::query("UPDATE users SET department = ?, last_modified = ? WHERE id = ?")
            .bind(value)
            .bind(&now)
            .bind(id),
        _ => return Ok(()), // Ignore unsupported fields
    };

    query.execute(pool).await?;
    Ok(())
}
