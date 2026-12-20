use axum::{Router, routing::get};

use crate::{
    routes::{
        health::health,
        root::root,
        users::{create_user, delete_user, get_user, update_user, user_list},
    },
    state::AppState,
};

mod health;
mod root;
mod users;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/users", get(user_list).post(create_user))
        .route(
            "/users/{id}",
            get(get_user).delete(delete_user).patch(update_user),
        )
        .with_state(state)
}
