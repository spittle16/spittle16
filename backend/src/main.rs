mod config {
    pub mod database;
}
mod routes;
mod handlers;
mod models;

use axum::{routing::get, Router};

use config::database::connect_db;

use routes::auth_routes::auth_routes;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db = connect_db().await;
    println!("database connected.");

    let app = Router::new()
        .nest(
            "/auth",
            auth_routes(db),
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
