use std::sync::{Arc, Mutex};

use crate::dto::user::User;

#[derive(Clone)]
pub struct AppState {
    pub next_count: Arc<Mutex<u32>>,
    pub user_list: Arc<Mutex<Vec<User>>>,
}

impl AppState {
    pub fn seed() -> Self {
        let seed = vec![
            User::new(
                1,
                "sanjusabu".to_string(),
                "sanjusabu@example.com".to_string(),
            ),
            User::new(2, "peely".to_string(), "peely@example.com".to_string()),
        ];

        let next_count = Arc::new(Mutex::new((seed.len() + 1) as u32));

        Self {
            next_count,
            user_list: Arc::new(Mutex::new(seed)),
        }
    }
}
