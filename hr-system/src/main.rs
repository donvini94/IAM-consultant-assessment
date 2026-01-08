//! HR System API - Authoritative source for employee data.
//!
//! Provides a read-only REST API with OpenAPI documentation.
//! Uses a file-based SQLite database seeded with fake employee data.
use std::path::Path;
mod db;
mod handlers;
mod models;
mod routes;
mod seed;

#[cfg(test)]
mod tests;

#[tokio::main]
async fn main() {
    println!("Initializing HR System...");

    let db_path = "hr-system.db";
    let db_exists = Path::new(db_path).exists();

    let pool = db::init_db().await.expect("Failed to initialize database");
    println!("Database initialized");
    if !db_exists {
        println!(" Seeding database...");
        let employees = seed::generate_employees(100);
        for employee in &employees {
            db::insert_employee(&pool, employee)
                .await
                .expect("Failed to insert employee");
        }
        println!("Seeded {} employees", employees.len());
    } else {
        println!("Database already exists, skipping seeding");
    }

    let app = routes::create_routes(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind to port 3000");

    println!("\nHR System running on http://localhost:3000");
    println!("API Documentation: http://localhost:3000/docs/");
    println!("Health Check: http://localhost:3000/health\n");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
