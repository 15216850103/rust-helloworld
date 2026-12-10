use axum::Json;

use crate::services;
use crate::utils::response::ApiResponse;

pub async fn check() -> Json<ApiResponse> {
    Json(services::health::check())
}
