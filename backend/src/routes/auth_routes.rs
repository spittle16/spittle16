use axum:: {routing::post, Router};

use sqlx::MySqlPool;

use crate::handlers::auth_handler;

pub fn auth_routes(db: MySqlPool) -> Router {
    Router::new()
        .route(
            "/register",
            post(auth_handler::register),
        )
        .with_state(db.clone())
}