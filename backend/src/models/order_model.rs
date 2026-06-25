use serde::{
    Deserialize,
    Serialize,
};

use sqlx::FromRow;
use rust_decimal::Decimal;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Order {
    pub id: u64,
    pub user_id: u64,
    pub order_no: String,
    pub amount: Decimal,
    pub status: String,
}