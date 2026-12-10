use axum::Json;
use axum::http::StatusCode;

use crate::utils::response::ApiResponse;

pub async fn handle() -> (StatusCode, Json<ApiResponse>) {
    (StatusCode::NOT_FOUND, Json(ApiResponse::not_found()))
}
