use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    dto::user::{CreateUser, UpdateUser, User},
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

pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<User>, StatusCode> {
    let user_list = state.user_list.lock().unwrap();
    user_list
        .iter()
        .find(|user| user.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
pub async fn delete_user(State(state): State<AppState>, Path(id): Path<u32>) -> StatusCode {
    let mut user_list = state.user_list.lock().unwrap();
    let user_count = user_list.len();
    user_list.retain(|user| user.id != id);

    if user_count > user_list.len() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateUser>,
) -> StatusCode {
    let mut user_list = state.user_list.lock().unwrap();
    match user_list.iter_mut().find(|user| user.id == id) {
        Some(user) => {
            if let Some(username) = payload.username {
                user.username = username
            }

            if let Some(email) = payload.email {
                user.email = email
            }
            StatusCode::OK
        }
        None => StatusCode::NOT_FOUND,
    }
}
