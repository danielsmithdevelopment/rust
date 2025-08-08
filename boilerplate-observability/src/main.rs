// src/main.rs
use warp::Filter;
use std::env;

#[tokio::main]
async fn main() {
    // Initialize logging
    env_logger::init();
    
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let port: u16 = port.parse().expect("PORT must be a number");
    
    log::info!("Starting hello-rust server on port {}", port);
    
    // Define the hello route
    let hello = warp::path("hello")
        .and(warp::get())
        .map(|| {
            log::info!("Received request to /hello endpoint");
            "Hello Rust!"
        });

    // Define the health check route
    let health = warp::path("health")
        .and(warp::get())
        .map(|| {
            log::info!("Health check requested");
            warp::reply::json(&serde_json::json!({
                "status": "healthy",
                "service": "hello-rust"
            }))
        });

    // Combine routes
    let routes = hello.or(health);

    // Start the server
    log::info!("Server is running on http://0.0.0.0:{}", port);
    warp::serve(routes)
        .run(([0, 0, 0, 0], port))
        .await;
}
