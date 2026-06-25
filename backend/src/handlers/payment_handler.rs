use axum::{
    extract::{
        Path,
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
use chrono::Utc;
use crate::models::payment_model::Payment;

use crate::app_state::AppState;

use redis::Commands;

#[derive(Deserialize)]
pub struct CreatePaymentRequest {
    pub order_id: u64,
}

#[derive(Serialize)]
pub struct CreatePaymentResponse {
    pub transaction_id: String,
    pub payment_status: String,
}

pub async fn create_payment (
    State(state): State<AppState>,
    Json(payload): Json<CreatePaymentRequest>
) -> Json<CreatePaymentResponse>{

    let transaction_id = format!(
        "TXN-{}",
        Uuid::new_v4()
    );

    let query = r#"
        INSERT INTO payments(
            order_id,
            transaction_id,
            payment_status
        )
        VALUES(?, ?, ?)
    "#;

    sqlx::query(query)
        .bind(payload.order_id)
        .bind(&transaction_id)
        .bind("PENDING")
        .execute(&state.db)
        .await
        .unwrap();

    Json(
        CreatePaymentResponse {
            transaction_id,
            payment_status: "PENDING".to_string(),
        }
    )
}

#[derive(Deserialize)]
pub struct PaymentWebhookRequest {
    pub transaction_id: String,
    pub payment_status: String,
}

pub async fn payment_webhook(
    State(state): State<AppState>,
    Json(payload): Json<PaymentWebhookRequest>,
) -> &'static str {

    // let query = r#"
    //     UPDATE payments
    //     SET
    //         payment_status = ?,
    //         paid_at = ?
    //     WHERE transaction_id = ?
    // "#;

    // sqlx::query(query)
    //     .bind(payload.payment_status)
    //     .bind(Utc::now())
    //     .bind(payload.transaction_id)
    //     .execute(&db)
    //     .await
    //     .unwrap();

    // "webhook success"

    let mut redis_conn = state
        .redis
        .get_connection()
        .unwrap();

    let payload = serde_json::json!({
        "transaction_id": payload.transaction_id,
        "payment_status": payload.payment_status,
        "paid_at": Utc::now().to_string(),
        "retry_count": 0
    });

    let _: () = redis_conn
        .lpush(
            "payment_queue",
            payload.to_string(),
        )
        .unwrap();

    "queue"
}

pub async fn get_payment(
    State(state): State<AppState>,
    Path(transaction_id): Path<String>
) -> Json<Payment> {

    let query = r#"
        SELECT
            id,
            order_id,
            transaction_id,
            payment_status
        FROM payments
        WHERE transaction_id = ?
    "#;

    let payment = sqlx::query_as::<_, Payment>(query)
        .bind(transaction_id)
        .fetch_one(&state.db)
        .await
        .unwrap();

    Json(payment)
}
