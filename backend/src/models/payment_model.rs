use serde::{
    Deserialize,
    Serialize,
};

use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Payment  {
    pub id: u64,
    pub order_id: u64,
    pub transaction_id: String,
    pub payment_status: String,
}