use axum::extract::Path;

pub async fn get_all_users() -> &'static str {
    "A list of users"
}

pub async fn get_user(Path(id): Path<u32>) -> String {
    format!("User {id}")
}
