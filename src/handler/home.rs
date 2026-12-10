use axum::Json;

use crate::services;
use crate::utils::response::ApiResponse;

pub async fn index() -> Json<ApiResponse> {
    Json(services::home::index())
}
