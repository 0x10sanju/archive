mod routes;

use crate::routes::router;

const ADDR: &str = "0.0.0.0";
const PORT: u16 = 3000;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = router();
    let listener = tokio::net::TcpListener::bind((ADDR, PORT)).await?;

    println!("Establishing connection to {ADDR}:{PORT}");
    axum::serve(listener, app).await?;

    Ok(())
}
