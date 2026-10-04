use axum::{Router, routing::get};

use crate::router::home::home;

pub mod home;

pub fn router() -> Router {
    Router::new().route("/", get(home))
}
