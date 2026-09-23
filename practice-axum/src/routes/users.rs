use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    dto::user::{CreateUser, User},
    state::AppState,
};

pub async fn user_list(State(state): State<AppState>) -> Json<Vec<User>> {
    let user_list = state.user_list.lock().unwrap();
    Json(user_list.clone())
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    let mut next_count = state.next_count.lock().unwrap();
    let mut user_list = state.user_list.lock().unwrap();

    let user = User {
        id: *next_count,
        username: payload.username,
        email: payload.email,
    };

    user_list.push(user.clone());
    *next_count += 1;

    (StatusCode::CREATED, Json(user))
}

pub async fn get_user(Path(id): Path<u32>) -> String {
    format!("get a user {id}")
}
pub async fn delete_user(Path(id): Path<u32>) -> String {
    format!("delete a user {id}")
}
