use axum::{Router, routing::get};
use sqlx::PgPool;

use crate::router::{
    home::home,
    users::{create_user, delete_user, get_all_users, get_user, replace_user, update_user},
};

pub mod home;
pub mod users;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/users", get(get_all_users).post(create_user))
        .route(
            "/users/{id}",
            get(get_user)
                .put(replace_user)
                .patch(update_user)
                .delete(delete_user),
        )
        .with_state(pool)
}
