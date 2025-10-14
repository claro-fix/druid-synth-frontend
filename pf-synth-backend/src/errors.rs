use axum::{http::StatusCode, response::{IntoResponse, Response}};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("internal error")]
    Internal,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(ErrorBody { code: "internal", message: "internal error" }),
            ).into_response(),
        }
    }
}
