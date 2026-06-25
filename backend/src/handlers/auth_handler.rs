use axum::{ extract::State, Json};

use serde:: Deserialize;
use sqlx::MySqlPool;

use bcrypt::{
    hash,
    verify,
    DEFAULT_COST,
};

use jsonwebtoken::{
    encode,
    EncodingKey,
    Header,
};

use chrono::{
    Utc,
    Duration,
};

use crate::models::jwt_claims::Claims;
use crate::app_state::AppState;

#[derive(Deserialize)]
pub struct RegisterRequest{
    pub email: String,
    pub password: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
)-> String {

    let hased_password = hash(
        payload.password,
        DEFAULT_COST,
    )
    .unwrap();

    let query = r#"
        INSERT INTO users(email, password)
        VALUES(?, ?)
    "#;

    sqlx::query(query)
    .bind(payload.email)
    .bind(hased_password)
    .execute(&state.db)
    .await
    .unwrap();

    "register success".to_string()
}

#[derive(Deserialize, Debug)]
pub struct LoginRequest{
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<String, String>{

    dbg!(&payload);
    let query = r#"
        SELECT id, email, password
        FROM users
        WHERE email = ?
    "#;

    let user = sqlx::query_as::<_, crate::models::user_model::User>(query)
        .bind(&payload.email)
        .fetch_one(&state.db)
        .await;
    dbg!(&user);
    
    if user.is_err(){
        return Err("Invalid email or password".to_string());
    }

    let user = user.unwrap();

    dbg!(&payload.password);

    dbg!(&user.password);

    let valid_password = verify(
        payload.password,
        &user.password,
    )
    .unwrap();

    dbg!(valid_password);

    if !valid_password {
        return Err("Invalid email or password".to_string());
    }

    let expiretion = Utc::now() + Duration::hours(24);

    let claims = Claims{
        sub: user.id.to_string(),
        exp: expiretion.timestamp() as usize,
    };

    let secret = std::env::var("JWT_SECRET")
        .unwrap();

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )
    .unwrap();

    Ok(token)
}