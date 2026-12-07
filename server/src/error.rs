use std::sync::Arc;

use axum::{
    Extension,
    response::{IntoResponse, Response},
};

use crate::responses::error::ErrorCode;

pub type AppResult<T> = Result<T, AppError>;
pub type BoxedError = Arc<dyn std::error::Error + Send + Sync>;

#[derive(Debug, Clone)]
pub struct AppError {
    pub inner: Option<BoxedError>,
    pub error_code: ErrorCode,
}

impl AppError {
    pub fn new(error_code: ErrorCode) -> Self {
        let inner = None;
        Self { inner, error_code }
    }

    pub fn new_with_inner<E: std::error::Error + Send + Sync + 'static>(
        error_code: ErrorCode,
        inner: E,
    ) -> Self {
        let inner: Option<BoxedError> = Some(Arc::new(inner));
        Self { inner, error_code }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        Extension(Arc::new(self)).into_response()
    }
}

impl From<tokio::io::Error> for AppError {
    fn from(error: tokio::io::Error) -> Self {
        Self::new_with_inner(ErrorCode::Internal, error)
    }
}

impl From<base64::DecodeError> for AppError {
    fn from(_error: base64::DecodeError) -> Self {
        Self::new(ErrorCode::InvalidData)
    }
}

impl From<axum::http::Error> for AppError {
    fn from(error: axum::http::Error) -> Self {
        Self::new_with_inner(ErrorCode::Internal, error)
    }
}
