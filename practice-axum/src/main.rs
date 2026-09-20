use axum::{Router, routing::get};

#[tokio::main]
async fn main() -> Result<(), String> {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health));

    let addr = "127.0.0.1:3000";
    
    let listener: tokio::net::TcpListener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|err| format!("{err}"))?;
    
    println!("Connecting to {addr}");
    
    axum::serve(listener, app)
        .await
        .map_err(|err| format!("{err}"))?;

    Ok(())
}

async fn root() -> &'static str {
    "Hello, World!"
}

async fn health() -> &'static str {
    "Ok"
}
