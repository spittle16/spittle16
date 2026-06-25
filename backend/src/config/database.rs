use sqlx::MySqlPool;

use redis::Client;

use std::time::Duration;
use tokio::time::sleep;

pub async fn connect_db() -> MySqlPool {
    
    for i in 0..30 {
        match MySqlPool::connect(&std::env::var("DATABASE_URL").unwrap()).await{
            Ok(pool) => {
                println!("MySQL connected");
                return pool;
            }
            Err(e) => {
                println!("waiting mysql... attempt {} {:?}", i, e);
                sleep(Duration::from_secs(5)).await;
            }
        }
    }

    panic!("Database connection failed after retries");
    // MySqlPool::connect(
    //     &std::env::var("DATABASE_URL").unwrap()
    // )
    // .await
    // .expect("Database connection failed.")
}

pub fn connect_redis() -> Client {

    Client::open(
        std::env::var("REDIS_URL").unwrap()
    )
    .unwrap()
}