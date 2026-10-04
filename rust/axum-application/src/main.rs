use std::net::Ipv4Addr;

mod router;

const ADDR: Ipv4Addr = Ipv4Addr::new(0, 0, 0, 0);
const PORT: u16 = 3000;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = router::router();
    let listener = tokio::net::TcpListener::bind((ADDR, PORT)).await?;

    println!("Starting Application http://localhost:{PORT}/");
    axum::serve(listener, app).await?;

    Ok(())
}
