use std::collections::HashMap;
use std::sync::Mutex;
use crate::models::Note;
use crate::db::DbPool;

pub struct AppState {
    pub notes: Mutex<HashMap<u64, Note>>,
    // Optional DB pool; if None, the app will use in-memory storage
    pub db_pool: Option<DbPool>,
    pub jwt_secret: String,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            notes: Mutex::new(HashMap::new()),
            db_pool: None,
            jwt_secret: String::new(),
        }
    }

    pub fn new_with_secret(jwt_secret: String) -> Self {
        Self {
            notes: Mutex::new(HashMap::new()),
            db_pool: None,
            jwt_secret,
        }
    }

    pub fn with_db(pool: DbPool, jwt_secret: String) -> Self {
        Self {
            notes: Mutex::new(HashMap::new()),
            db_pool: Some(pool),
            jwt_secret,
        }
    }
}
