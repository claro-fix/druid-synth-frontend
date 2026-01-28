use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use std::borrow::Cow;
use uuid::Uuid;
use tracing::error;
use crate::middleware::current_trace_id;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("internal error")]
    Internal { detail: Option<String> },
    #[error("timeout")]
    Timeout,
    #[error("not found")]
    NotFound { code: Cow<'static, str>, message: Cow<'static, str> },
    #[error("invalid input")]
    Invalid { code: Cow<'static, str>, message: Cow<'static, str> },
    #[error("payload too large")]
    TooLarge { code: Cow<'static, str>, message: Cow<'static, str> },
    #[error("render failed")]
    RenderFailed { code: Cow<'static, str>, message: Cow<'static, str> },
    #[error("conflict")]
    Conflict { code: Cow<'static, str>, message: Cow<'static, str> },

    #[error("unsupported value")]
    UnsupportedValue { message: Cow<'static, str> },

    #[error("invalid activation set")]
    InvalidActivationSet { message: Cow<'static, str> },
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: Cow<'a, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    trace_id: Option<Cow<'a, str>>,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Internal { detail } => {
                // Use request-scoped trace id if available; otherwise create a new one
                let trace = current_trace_id().unwrap_or_else(|| Uuid::new_v4().to_string());
                match detail {
                    Some(ref d) => error!(%trace, detail=%d, "internal error"),
                    None => error!(%trace, "internal error"),
                }
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(ErrorBody { code: "internal", message: Cow::Borrowed("internal error"), trace_id: Some(Cow::Owned(trace)) }),
                )
                    .into_response()
            }
            ApiError::Timeout => {
                (StatusCode::GATEWAY_TIMEOUT, axum::Json(ErrorBody { code: "timeout", message: Cow::Borrowed("render timeout"), trace_id: None }))
                    .into_response()
            }
            ApiError::NotFound { code, message } => (StatusCode::NOT_FOUND, axum::Json(ErrorBody { code: &code, message, trace_id: None })).into_response(),
            ApiError::Invalid { code, message } => (StatusCode::BAD_REQUEST, axum::Json(ErrorBody { code: &code, message, trace_id: None })).into_response(),
            ApiError::TooLarge { code, message } => {
                (StatusCode::PAYLOAD_TOO_LARGE, axum::Json(ErrorBody { code: &code, message, trace_id: None })).into_response()
            }
            ApiError::RenderFailed { code, message } => {
                (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(ErrorBody { code: &code, message, trace_id: None })).into_response()
            }
            ApiError::Conflict { code, message } => (StatusCode::CONFLICT, axum::Json(ErrorBody { code: &code, message, trace_id: None })).into_response(),

            ApiError::UnsupportedValue { message } => (
                StatusCode::BAD_REQUEST,
                axum::Json(ErrorBody { code: "unsupported_value", message, trace_id: None }),
            )
                .into_response(),

            ApiError::InvalidActivationSet { message } => (
                StatusCode::BAD_REQUEST,
                axum::Json(ErrorBody { code: "invalid_activation_set", message, trace_id: None }),
            )
                .into_response(),
        }
    }
}

pub trait ResultAnyhowExt<T> {
    fn internal_ctx(self, ctx: impl Into<String>) -> Result<T, ApiError>;
}

impl<T, E> ResultAnyhowExt<T> for Result<T, E>
where
    E: std::fmt::Display,
{
    fn internal_ctx(self, ctx: impl Into<String>) -> Result<T, ApiError> {
        self.map_err(|e| ApiError::Internal { detail: Some(format!("{}: {}", ctx.into(), e)) })
    }
}
