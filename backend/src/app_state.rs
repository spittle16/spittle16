use sqlx::MySqlPool;

use redis::Client;

#[derive(Clone)]

pub struct AppState {

    pub db: MySqlPool,

    pub redis: Client,
}