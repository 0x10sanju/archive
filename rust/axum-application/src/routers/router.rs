use axum::{Router, routing::get};

use crate::routers::{
    root::root,
    users::{get_all_users, get_user},
};

pub fn router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/users", get(get_all_users))
        .route("/users/{id}", get(get_user))
}
