use axum::{
    middleware,
    routing::get,
    Router,
};

use crate::{
    handlers::user_handlers,
    middlewares::auth_middleware::auth_middleware,
};

pub fn user_routes() -> Router {

    Router::new()

        .route(
            "/profile",
            get(user_handlers::profile),
        )

        .route_layer(
            middleware::from_fn(auth_middleware),
        )
}