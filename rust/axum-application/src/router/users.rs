use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use crate::dto::user::{CreateUser, User};

pub async fn create_user(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let user: User =
        sqlx::query_as("INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email")
            .bind(payload.name)
            .bind(payload.email)
            .fetch_one(&pool)
            .await
            .map_err(|err| {
                match err.as_database_error() {
                    Some(db_error) if db_error.is_unique_violation() => StatusCode::CONFLICT,
                    _ => StatusCode::INTERNAL_SERVER_ERROR
                }
            })?;

    Ok((StatusCode::CREATED, Json(user)))
}
pub async fn get_all_users(
    State(pool): State<PgPool>,
) -> Result<(StatusCode, Json<Vec<User>>), StatusCode> {
    let users: Vec<User> = sqlx::query_as("SELECT id, name, email FROM users")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok((StatusCode::OK, Json(users)))
}
