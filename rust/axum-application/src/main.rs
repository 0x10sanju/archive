use std::{io::Result, net::Ipv4Addr};

use tokio::net::TcpListener;

use crate::routers::router::router;
mod routers;

const ADDR: Ipv4Addr = Ipv4Addr::new(0, 0, 0, 0);
const PORT: u16 = 3000;

#[tokio::main]
async fn main() -> Result<()> {
    let app = router();
    let listener: TcpListener = TcpListener::bind((ADDR, PORT)).await?;

    println!("Starting application http://localhost:3000");
    axum::serve(listener, app).await?;

    Ok(())
}
