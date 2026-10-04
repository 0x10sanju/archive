use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use crate::dto::user::{CreateUser, UpdateUser, User};

// Get /users/{id}
pub async fn get_user(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let user: User = sqlx::query_as("SELECT id, name, email FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok((StatusCode::OK, Json(user)))
}

// Get /users
pub async fn get_all_users(
    State(pool): State<PgPool>,
) -> Result<(StatusCode, Json<Vec<User>>), StatusCode> {
    let users: Vec<User> = sqlx::query_as("SELECT id, name, email FROM users")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok((StatusCode::OK, Json(users)))
}

// Post /users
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
            .map_err(|err| match err.as_database_error() {
                Some(db_err) if db_err.is_unique_violation() => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            })?;

    Ok((StatusCode::CREATED, Json(user)))
}

// Patch /users/{id}
pub async fn update_user(
    Path(id): Path<i64>,
    State(pool): State<PgPool>,
    Json(payload): Json<UpdateUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    if let (Some(name), Some(email)) = (&payload.name, &payload.email) {
        let user: User = sqlx::query_as(
            "UPDATE users SET name = $1, email = $2 WHERE id = $3 RETURNING id, name, email",
        )
        .bind(name)
        .bind(email)
        .bind(id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        return Ok((StatusCode::OK, Json(user)));
    } else if let (Some(name), None) = (&payload.name, &payload.email) {
        let user: User = sqlx::query_as("UPDATE users SET name = $1 WHERE id = $2")
            .bind(name)
            .bind(id)
            .fetch_one(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        return Ok((StatusCode::OK, Json(user)));
    } else if let (None, Some(email)) = (&payload.name, &payload.email) {
        let user: User = sqlx::query_as("UPDATE users SET email = $1 WHERE id = $2")
            .bind(email)
            .bind(id)
            .fetch_one(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        return Ok((StatusCode::OK, Json(user)));
    }

    Err(StatusCode::INTERNAL_SERVER_ERROR)
}
