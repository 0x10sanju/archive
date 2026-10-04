use axum::{Router, routing::get};
use sqlx::PgPool;

use crate::router::{
    home::home,
    users::{create_user, get_all_users},
};

pub mod home;
pub mod users;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/users", get(get_all_users).post(create_user))
        .with_state(pool)
}
