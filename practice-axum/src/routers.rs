mod health;
mod root;

use axum::{Router, routing::get};

use crate::routers::{health::health, root::root};

pub fn router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}
