use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    auth::token::ACCESS_TOKEN_VALIDITY_DURATION, middleware::auth::REFRESH_TOKEN_COOKIE,
    responses::json::PrettyJson,
};

// 60 days
const REFRESH_TOKEN_MAX_AGE: usize = 2 * 30 * 24 * 60 * 60;

#[derive(utoipa::ToSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub access_token: String,
    pub expires_in: u64,
    #[serde(skip)]
    pub refresh_token: String,
}

impl LoginResponse {
    pub fn new(access_token: String, refresh_token: String) -> Self {
        let expires_in = ACCESS_TOKEN_VALIDITY_DURATION.as_secs();
        Self {
            access_token,
            expires_in,
            refresh_token,
        }
    }
}

#[derive(utoipa::ToSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshResponse {
    pub access_token: String,
    #[serde(skip)]
    pub refresh_token: String,
}

impl RefreshResponse {
    pub fn new(access_token: String, refresh_token: String) -> Self {
        Self {
            access_token,
            refresh_token,
        }
    }
}

impl IntoResponse for LoginResponse {
    fn into_response(self) -> Response {
        (
            StatusCode::OK,
            [
                (header::CACHE_CONTROL, "no-store"),
                (header::PRAGMA, "no-cache"),
                (
                    header::SET_COOKIE,
                    &set_refresh_token_cookie(&self.refresh_token, REFRESH_TOKEN_MAX_AGE),
                ),
            ],
            PrettyJson(self),
        )
            .into_response()
    }
}

impl IntoResponse for RefreshResponse {
    fn into_response(self) -> Response {
        (
            StatusCode::OK,
            [
                (header::CACHE_CONTROL, "no-store"),
                (header::PRAGMA, "no-cache"),
                (
                    header::SET_COOKIE,
                    &set_refresh_token_cookie(&self.refresh_token, REFRESH_TOKEN_MAX_AGE),
                ),
            ],
            PrettyJson(self),
        )
            .into_response()
    }
}

fn set_refresh_token_cookie(refresh_token: &str, max_age: usize) -> String {
    // Secure; can only be added when using HTTPS
    format!(
        "{}={}; HttpOnly; SameSite=Strict; Max-Age={}",
        REFRESH_TOKEN_COOKIE, refresh_token, max_age
    )
}

fn reset_refresh_token_cookie() -> String {
    set_refresh_token_cookie("", 0)
}

pub struct LogoutResponse;

impl IntoResponse for LogoutResponse {
    fn into_response(self) -> Response {
        (
            StatusCode::NO_CONTENT,
            [
                (header::CACHE_CONTROL, "no-store"),
                (header::PRAGMA, "no-cache"),
                (header::SET_COOKIE, &reset_refresh_token_cookie()),
            ],
        )
            .into_response()
    }
}
