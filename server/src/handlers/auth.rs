use axum::{Extension, extract::State};

use crate::{
    auth::token::generate_access_token,
    error::AppResult,
    models::{RefreshTokenModel, UserModel},
    responses::auth::{LoginResponse, LogoutResponse, RefreshResponse},
    routes::{LOGIN_PATH, LOGOUT_PATH, REFRESH_PATH},
    state::AppState,
};

#[axum::debug_handler]
#[utoipa::path(post, path = LOGIN_PATH, responses((status = 200, body = LoginResponse)))]
pub async fn login(
    State(state): State<AppState>,
    Extension(user): Extension<UserModel>,
) -> AppResult<LoginResponse> {
    let access_token = generate_access_token(user.id)?;
    let refresh_token = state
        .auth_service
        .generate_refresh_token_from_login(user.id)
        .await?;
    Ok(LoginResponse::new(access_token, refresh_token))
}

#[axum::debug_handler]
#[utoipa::path(post, path = REFRESH_PATH, responses((status = 200, body = RefreshResponse)))]
pub async fn refresh(
    State(state): State<AppState>,
    Extension(refresh_token): Extension<RefreshTokenModel>,
) -> AppResult<RefreshResponse> {
    let access_token = generate_access_token(refresh_token.user_id)?;
    let composite_refresh_token = state
        .auth_service
        .cycle_refresh_token(&refresh_token)
        .await?;
    Ok(RefreshResponse::new(access_token, composite_refresh_token))
}

#[axum::debug_handler]
#[utoipa::path(post, path = LOGOUT_PATH, responses((status = 200)))]
pub async fn logout(
    State(state): State<AppState>,
    Extension(refresh_token): Extension<RefreshTokenModel>,
) -> AppResult<LogoutResponse> {
    let _ = state
        .auth_service
        .mark_refresh_token_as_used(&refresh_token)
        .await?;
    Ok(LogoutResponse)
}
