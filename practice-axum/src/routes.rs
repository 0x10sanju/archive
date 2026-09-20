use axum::{Router, routing::get};

use crate::routes::{health::health, root::root};

pub mod health;
pub mod root;

pub fn router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}
