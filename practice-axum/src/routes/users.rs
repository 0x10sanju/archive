use axum::extract::Path;

pub async fn user_list() -> &'static str {
    "list of users"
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
