//! Target SaaS SCIM 2.0 API
//!
//! This service provides a SCIM 2.0 compliant API for user provisioning.
//! Uses an in-memory SQLite database that resets on each restart.

mod db;
mod handlers;
mod models;
mod routers;
mod scim;

#[cfg(test)]
mod tests;

#[tokio::main]
async fn main() {
    println!("Initializing Target SaaS SCIM API...");

    // Initialize database
    let pool = db::init_db()
        .await
        .expect("Failed to initialize database");
    println!("Database initialized");

    // Create routes
    let app = routers::create_routes(pool);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
        .await
        .expect("Failed to bind to port 3001");

    println!("\nTarget SaaS SCIM API running on http://localhost:3001");
    println!("Discovery Endpoints:");
    println!("   - http://localhost:3001/scim/v2/ServiceProviderConfig");
    println!("   - http://localhost:3001/scim/v2/Schemas");
    println!("   - http://localhost:3001/scim/v2/ResourceTypes");
    println!("User Endpoints:");
    println!("   - http://localhost:3001/scim/v2/Users");
    println!("Health Check: http://localhost:3001/health\n");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
