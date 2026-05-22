use axum::{ extract::State, Json};

use serde:: Deserialize;
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct RegisterRequest{
    pub email: String,
    pub password: String,
}

pub async fn register(
    State(db): State<MySqlPool>,
    Json(payload): Json<RegisterRequest>,
)-> String {
    let query = r#"
        INSERT INTO users(email, password)
        VALUES(?, ?)
    "#;

    sqlx::query(query)
    .bind(payload.email)
    .bind(payload.password)
    .execute(&db)
    .await
    .unwrap();

    "register success".to_string()
}