use axum::{Router, routing::get};

use crate::routes::{health::health, root::root};

mod health;
mod root;
mod users;

pub fn app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}
