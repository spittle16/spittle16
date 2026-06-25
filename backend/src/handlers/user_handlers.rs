use axum::{
    extract::{
        Extension,
        State,
    },
    Json,
};

use serde::Serialize;

use sqlx::MySqlPool;
use crate::models::{
    jwt_claims::Claims,
    user_model::User,
};
use crate::app_state::AppState;

#[derive(Serialize)]
pub struct UserResponse {
    pub id: u64,
    pub email: String,
}


pub async fn profile(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Json<UserResponse> {

    let query = r#"
        SELECT id, email, password
        FROM users WHERE id = ?
    "#;

    let user = sqlx::query_as::<_, User>(query)
        .bind(claims.sub)
        .fetch_one(&state.db)
        .await
        .unwrap();

    Json(
        UserResponse {
            id: user.id,
            email: user.email,
        }
    )
}