use std::process::ExitCode;

use axum::{Router, routing::get};

#[tokio::main]
async fn main() -> ExitCode {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health));

    let addr = "localhost:3000";
    if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
        println!("Connecting to {}", addr);
        if let Err(err) = axum::serve(listener, app).await {
            eprintln!("Failed to start the application: {}", err);
            return ExitCode::FAILURE;
        }
    } else {
        eprintln!("Failed to bind to: {}", addr);
        return ExitCode::FAILURE;
    }

    return ExitCode::SUCCESS;
}

async fn root() -> &'static str {
    "Hello, World!"
}

async fn health() -> &'static str {
    "Ok"
}
