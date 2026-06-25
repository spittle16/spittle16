use axum::{
    middleware,
    routing::{
        get,
        post,
    },
    Router,
};

use sqlx::MySqlPool;

use crate::{
    handlers::{
        auth_handler,
        user_handlers,
        order_handler,
        payment_handler,
    },
    middlewares::auth_middleware::auth_middleware,
};

use crate::app_state::AppState;

pub fn create_routes(
    // db: MySqlPool,
    state: AppState,
) -> Router {

    let auth_routes = Router::new()

        .route(
            "/register",
            post(auth_handler::register),
        )

        .route(
            "/login",
            post(auth_handler::login),
        )

        .with_state(state.clone());

    let user_routes = Router::new()

        .route(
            "/me",
            get(user_handlers::profile),
        )

        .with_state(state.clone())

        .route_layer(
            middleware::from_fn(auth_middleware),
        );

    let order_routes = Router::new()
        .route(
            "/",
            post(order_handler::create_order),
        )

        .route(
            "/",
            get(order_handler::get_orders),
        )

        .with_state(state.clone())

        .route_layer(
            middleware::from_fn(auth_middleware),
        );

    let payment_routes = Router::new()
        .route(
            "/create",
            post(payment_handler::create_payment)
        )

        .route(
            "/webhook",
            post(payment_handler::payment_webhook)
        )

        .route(
            "/{transaction_id}",
            get(payment_handler::get_payment)
        )

        .with_state(state.clone());

    Router::new()

        .route(
            "/health",
            get(|| async {
                println!("HEALTH HIT");
                 "OK"
                 })
        )

        .nest("/auth", auth_routes)

        .nest("/users", user_routes)

        .nest("/orders", order_routes)

        .nest("/payments", payment_routes)
}