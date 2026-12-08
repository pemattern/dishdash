use axum::{Extension, extract::State};
use uuid::Uuid;

use crate::{
    auth::token::Claims,
    error::AppResult,
    payloads::user::{CreateUserRequest, UpdateUserRequest, UserResponse},
    requests::{app_path::AppPath, validated_json::ValidatedJson},
    responses::{Delete, Get, Patch, Post, error::ErrorResponse},
    routes::{ME_PATH, USER_ID_PATH, USERS_PATH},
    state::AppState,
};

const USERS_TAG: &str = "Users";

#[axum::debug_handler]
#[utoipa::path(
    get,
    path = USER_ID_PATH,
    params(("user_id" = Uuid, Path, description = "User UUID")),
    responses(
        (status = OK, body = UserResponse),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = USERS_TAG,
)]
pub async fn get_user(
    State(state): State<AppState>,
    AppPath(user_id): AppPath<Uuid>,
) -> AppResult<Get<UserResponse>> {
    let user = state.user_service.find_user_by_id(user_id).await?;
    Ok(user.into())
}

#[axum::debug_handler]
#[utoipa::path(
    get,
    path = ME_PATH,
    responses(
        (status = OK, body = UserResponse),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = USERS_TAG,
)]
pub async fn get_me(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> AppResult<Get<UserResponse>> {
    let id = claims.sub;
    let user = state.user_service.find_user_by_id(id).await?;
    Ok(user.into())
}

#[axum::debug_handler]
#[utoipa::path(
    post,
    path = USERS_PATH,
    request_body = CreateUserRequest,
    responses(
        (status = CREATED, body = UserResponse),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = USERS_TAG,
)]
pub async fn post_user(
    State(state): State<AppState>,
    ValidatedJson(user): ValidatedJson<CreateUserRequest>,
) -> AppResult<Post<UserResponse>> {
    let user = state.user_service.create_user(user).await?;
    Ok(user.into())
}

#[axum::debug_handler]
#[utoipa::path(
    patch,
    path = USER_ID_PATH,
    params(("user_id" = Uuid, Path, description = "User UUID")),
    request_body = UpdateUserRequest,
    responses(
        (status = OK, body = UserResponse),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = USERS_TAG,
)]
pub async fn patch_user(
    State(state): State<AppState>,
    AppPath(user_id): AppPath<Uuid>,
    ValidatedJson(user): ValidatedJson<UpdateUserRequest>,
) -> AppResult<Patch<UserResponse>> {
    let user = state.user_service.update_user(user_id, user).await?;
    Ok(user.into())
}

#[axum::debug_handler]
#[utoipa::path(
    delete,
    path = USER_ID_PATH,
    params(("user_id" = Uuid, Path, description = "User UUID")),
    responses(
        (status = NO_CONTENT),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = USERS_TAG,
)]
pub async fn delete_user(
    State(state): State<AppState>,
    AppPath(user_id): AppPath<Uuid>,
) -> AppResult<Delete> {
    let user = state.user_service.delete_user(user_id).await?;
    Ok(user.into())
}
