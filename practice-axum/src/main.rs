mod routers;

const ADDR: &str = "0.0.0.0";
const PORT: u16 = 3000;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = routers::router();

    println!("Binding TCP connection to {ADDR}:{PORT}");
    let listener = tokio::net::TcpListener::bind((ADDR, PORT)).await?;

    println!("Starting application http://{ADDR}:{PORT}");
    axum::serve(listener, app).await?;

    Ok(())
}
