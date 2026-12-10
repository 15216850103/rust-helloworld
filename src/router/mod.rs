use axum::Router;
use axum::routing::get;

use crate::handler;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(handler::home::index))
        .route("/health", get(handler::health::check))
        .fallback(handler::not_found::handle)
}
