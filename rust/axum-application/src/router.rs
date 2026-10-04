use axum::{Router, routing::get};
use sqlx::PgPool;

use crate::router::home::home;

pub mod home;

pub fn router(pool: PgPool) -> Router {
    Router::new().route("/", get(home)).with_state(pool)
}
