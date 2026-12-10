use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T = Value> {
    pub code: i32,
    pub message: String,
    pub data: T,
}

impl ApiResponse<Value> {
    pub fn ok() -> Self {
        Self {
            code: 0,
            message: "ok".to_string(),
            data: Value::Null,
        }
    }

    pub fn not_found() -> Self {
        Self {
            code: 404,
            message: "not found".to_string(),
            data: Value::Null,
        }
    }

    #[allow(dead_code)]
    pub fn fail(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: Value::Null,
        }
    }
}

impl<T: Serialize> ApiResponse<T> {
    #[allow(dead_code)]
    pub fn ok_data(data: T) -> Self {
        Self {
            code: 0,
            message: "ok".to_string(),
            data,
        }
    }
}
