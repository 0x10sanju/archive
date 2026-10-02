use axum::{Router, routing::get};

use crate::routers::root::root;

pub fn router() -> Router {
    Router::new().route("/", get(root))
}
