use axum::{
    extract::{
        Extension,
        State,
    },
    Json,
};

use serde::{
    Deserialize,
    Serialize,
};

use sqlx::MySqlPool;

use uuid::Uuid;

use crate::models::{
    jwt_claims::Claims,
    order_model::Order,
};

use rust_decimal::Decimal;
use crate::app_state::AppState;

#[derive(Deserialize)]
pub struct CreateOrderRequest {
    pub amount: Decimal,
}

#[derive(Serialize)]
pub struct CreateOrderResponse {
    pub id: u64,
    pub order_no: String,
    pub amount:  Decimal,
    pub status: String,
}

pub async fn create_order(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateOrderRequest>,
) -> Json<CreateOrderResponse> {

    let order_no = format!(
        "ORD-{}",
        Uuid::new_v4()
    );

    let query = r#"
        INSERT INTO orders(
            user_id,
            order_no,
            amount,
            status
        )
        VALUES(?, ?, ?, ?)
    "#;

    let result = sqlx::query(query)
        .bind(claims.sub.parse::<u64>().unwrap())
        .bind(&order_no)
        .bind(payload.amount)
        .bind("PENDING")
        .execute(&state.db)
        .await
        .unwrap();

    let order_id = result.last_insert_id();

    Json(
        CreateOrderResponse {

            id: order_id,

            order_no,

            amount: payload.amount,

            status: "PENDING".to_string(),
        }
    )
}

pub async fn get_orders(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Json<Vec<Order>> {
    
    let query = r#"
        SELECT id, user_id, order_no, amount, status
        FROM orders
        WHERE user_id = ?
        ORDER BY id DESC
    "#;

    let orders = sqlx::query_as::<_, Order>(query)
        .bind(claims.sub.parse::<u64>().unwrap())
        .fetch_all(&state.db)
        .await
        .unwrap();
    dbg!(&orders);

    Json(orders)
}