use serde::{Deserialize, Serialize};

use sqlx::FromRow;
#[derive(Debug, Serialize, Deserialize, FromRow,)]

pub struct User {
    pub id: u64,
    pub email: String,
    pub password: String,
}