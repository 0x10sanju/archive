mod routes;
mod dto;
mod state;

use std::net::Ipv4Addr;

const ADDR: Ipv4Addr = Ipv4Addr::new(0, 0, 0, 0);
const PORT: u16 = 3000;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = routes::app();

    println!("Binding TCP connection to {ADDR}:{PORT}");
    let listener = tokio::net::TcpListener::bind((ADDR, PORT)).await?;

    println!("Starting application http://{ADDR}:{PORT}/");
    axum::serve(listener, app).await?;

    Ok(())
}
