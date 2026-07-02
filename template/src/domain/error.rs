use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Serialize)]
pub struct CommonError {
    pub message: String,
    pub code: u32,
}

impl CommonError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 1,
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 2,
        }
    }
}

impl std::fmt::Display for CommonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error: {}, Code: {}", self.message, self.code)
    }
}

impl std::error::Error for CommonError {}

#[derive(Debug, Error)]
#[error("{inner}")]
pub struct ApiError {
    inner: CommonError,
    status: StatusCode,
}

impl ApiError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            inner: CommonError::bad_request(message),
            status: StatusCode::BAD_REQUEST,
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            inner: CommonError::internal(message),
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self {
            inner: CommonError {
                message: message.into(),
                code: 3,
            },
            status: StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

impl From<CommonError> for ApiError {
    fn from(error: CommonError) -> Self {
        let status = match error.code {
            1 => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        Self {
            inner: error,
            status,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(&self.inner)).into_response()
    }
}

#[derive(Debug, Error)]
#[error("{message}")]
pub struct RepositoryError {
    pub message: String,
}

impl From<RepositoryError> for CommonError {
    fn from(error: RepositoryError) -> Self {
        Self::internal(error.message)
    }
}
