use axum::{
    http::{StatusCode, Uri},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{error::AppError, responses::json::PrettyJson};

#[derive(Debug, Default, Clone, Serialize, ToSchema)]
pub enum ErrorCode {
    #[default]
    Internal,
    ResourceNotFound,
    HttpMethod,
    InvalidBasicAuth,
    MissingBasicAuth,
    InvalidAccessToken,
    MissingAccessToken,
    InvalidRefreshToken,
    MissingRefreshToken,
    ExpiredRefreshToken,
    MissingUuidPath,
    AlreadyExists,
    InvalidData,
    InvalidJsonSyntax,
    MissingJsonContentType,
    InvalidQueryParameter,
    UnsupportedImageFormat,
}

#[derive(Debug, Default, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    title: String,
    status: u16,
    error_code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    instance: Option<String>,
}

impl ErrorResponse {
    pub fn detail(mut self, detail: &str) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn instance(mut self, instance: Uri) -> Self {
        self.instance = Some(instance.to_string());
        self
    }

    pub fn get_status(&self) -> u16 {
        self.status
    }

    pub fn bad_request(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::BAD_REQUEST, error_code)
    }

    pub fn unauthorized(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, error_code)
    }

    pub fn not_found(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::NOT_FOUND, error_code).detail("The requested resource was not found")
    }

    pub fn method_not_allowed(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::METHOD_NOT_ALLOWED, error_code)
            .detail("HTTP method used is not allowed for the request URL")
    }

    pub fn request_timeout(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::REQUEST_TIMEOUT, error_code)
    }

    pub fn conflict(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::CONFLICT, error_code)
    }

    pub fn unsupported_media_type(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::UNSUPPORTED_MEDIA_TYPE, error_code)
    }

    pub fn unprocessable_content(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, error_code)
    }

    pub fn internal_server_error(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, error_code)
            .detail("An unexpected error occured while processing the request")
    }

    pub fn service_unavailable(error_code: ErrorCode) -> Self {
        Self::new(StatusCode::SERVICE_UNAVAILABLE, error_code)
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        (StatusCode::from_u16(self.status).unwrap(), PrettyJson(self)).into_response()
    }
}

impl From<AppError> for ErrorResponse {
    fn from(error: AppError) -> Self {
        match error.error_code {
            ErrorCode::Internal => Self::internal_server_error(error.error_code),
            ErrorCode::ResourceNotFound => Self::not_found(error.error_code),
            ErrorCode::HttpMethod => Self::method_not_allowed(error.error_code),
            ErrorCode::InvalidBasicAuth => {
                Self::unauthorized(error.error_code).detail("Incorrect email or password")
            }
            ErrorCode::MissingBasicAuth => Self::bad_request(error.error_code)
                .detail("Missing `authorization` header for basic authentication"),
            ErrorCode::InvalidAccessToken => {
                Self::unauthorized(error.error_code).detail("Access token is invalid")
            }
            ErrorCode::MissingAccessToken => Self::bad_request(error.error_code)
                .detail("Missing `authorization` header for bearer token authentication"),
            ErrorCode::InvalidRefreshToken => {
                Self::unauthorized(error.error_code).detail("Refresh token is invalid")
            }
            ErrorCode::MissingRefreshToken => {
                Self::bad_request(error.error_code).detail("Missing `refresh_token` cookie")
            }
            ErrorCode::ExpiredRefreshToken => {
                Self::unauthorized(error.error_code).detail("Refresh token is expired")
            }
            ErrorCode::MissingUuidPath => {
                Self::bad_request(error.error_code).detail("Missing id in request path")
            }
            ErrorCode::AlreadyExists => {
                Self::conflict(error.error_code).detail("Resource already exists")
            }
            ErrorCode::InvalidData => Self::unprocessable_content(error.error_code)
                .detail("Request body contains invalid data"),
            ErrorCode::InvalidJsonSyntax => {
                Self::bad_request(error.error_code).detail("JSON syntax error in request body")
            }
            ErrorCode::MissingJsonContentType => Self::unsupported_media_type(error.error_code)
                .detail("Missing `content-type: application/json` request header"),
            ErrorCode::InvalidQueryParameter => Self::bad_request(error.error_code)
                .detail("Request query parameters could not be deserialized"),
            ErrorCode::UnsupportedImageFormat => {
                Self::bad_request(error.error_code).detail("Image format is not supported")
            }
        }
    }
}

impl ErrorResponse {
    fn new(status_code: StatusCode, error_code: ErrorCode) -> Self {
        Self {
            title: status_code
                .canonical_reason()
                .unwrap_or_else(|| "Unknown")
                .into(),
            status: status_code.as_u16(),
            error_code,
            detail: None,
            instance: None,
        }
    }
}
