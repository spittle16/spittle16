use sqlx::MySqlPool;

pub async fn connect_db() -> MySqlPool {
    MySqlPool::connect(
        &std::env::var("DATABASE_URL").unwrap()
    )
    .await
    .expect("Database connection failed.")
}