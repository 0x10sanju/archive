use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::{PgPool, Postgres};

use crate::dto::user::{CreateUser, ReplaceUser, UpdateUser, User};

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

// Put /users/{id}
pub async fn replace_user(
    Path(id): Path<i64>,
    State(pool): State<PgPool>,
    Json(payload): Json<ReplaceUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let user: Option<User> = sqlx::query_as(
        "UPDATE users SET name = $1, email = $2 WHERE id = $3 RETURNING id, name, email",
    )
    .bind(payload.name)
    .bind(payload.email)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    user.map(|user| (StatusCode::OK, Json(user)))
        .ok_or(StatusCode::NOT_FOUND)
}

// Patch /users/{id}
pub async fn update_user(
    Path(id): Path<i64>,
    State(pool): State<PgPool>,
    Json(payload): Json<UpdateUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let user = sqlx::query_as::<Postgres, User>(
        "UPDATE users SET name = COALESCE($1, name), email = COALESCE($2, email) WHERE id = $3 RETURNING id, name, email",
    )
    .bind(payload.name)
    .bind(payload.email)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    user.map(|u| (StatusCode::OK, Json(u)))
        .ok_or(StatusCode::NOT_FOUND)
}

// Delete /users/{id}
pub async fn delete_user(
    Path(id): Path<i64>,
    State(pool): State<PgPool>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Err(StatusCode::NO_CONTENT)
    }
}
