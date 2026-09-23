use axum::{Json, extract::{Path, State}};

use crate::{dto::user::User, state::AppState};

pub async fn user_list(State(state): State<AppState>) -> Json<Vec<User>> {
    let state = state.user_list.lock().unwrap();
    Json(state.clone())
}

pub async fn create_user() -> &'static str {
    "create a user"
}

pub async fn get_user(Path(id): Path<u32>) -> String {
    format!("get a user {id}")
}
pub async fn delete_user(Path(id): Path<u32>) -> String {
    format!("delete a user {id}")
}
