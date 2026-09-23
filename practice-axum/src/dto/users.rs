use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Users {
    pub id: u32,
    pub username: String,
    pub email: String,
}

#[derive(Deserialize)]
pub struct CreateUser {
    pub username: String,
    pub email: String,
}
