use std::{env, error::Error, net::Ipv4Addr};

use sqlx::PgPool;

mod dto;
mod router;

const ADDR: Ipv4Addr = Ipv4Addr::new(0, 0, 0, 0);
const PORT: u16 = 3000;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;
    let url: String = env::var("DB_URL")?;
    let pool = PgPool::connect(&url).await?;

    sqlx::migrate!().run(&pool).await?;

    let app = router::router(pool);
    let listener = tokio::net::TcpListener::bind((ADDR, PORT)).await?;

    println!("Starting Application http://localhost:{PORT}/");
    axum::serve(listener, app).await?;

    Ok(())
}
