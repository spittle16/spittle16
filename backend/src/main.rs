mod config {
    pub mod database;
}
mod routes;
mod handlers;
mod models;
mod middlewares;
mod app_state;


use axum::{routing::get, Router};

use config::database::{
    connect_db,
    connect_redis,
};

use routes::create_routes;

use app_state::AppState;

use tower_http::cors::CorsLayer;

// use routes::{
//     auth_routes::auth_routes,
//     user_routes::user_routes,
// };

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db = connect_db().await;
    let redis = connect_redis();

    let state = AppState {
        db,
        redis,
    };
    println!("database connected.");

    let app = create_routes(state)
        .layer(
            CorsLayer::permissive()
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8010")
        .await
        .unwrap();

    println!("server running");

    axum::serve(listener, app)
        .await
        .unwrap();
}

async fn root() -> &'static str {
    "payment api"
}
