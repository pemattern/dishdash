use crate::handlers::auth::__path_login;
use crate::handlers::auth::__path_logout;
use crate::handlers::auth::__path_refresh;
use axum::middleware;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    handlers::auth::{login, logout, refresh},
    middleware::auth::{validate_basic_auth_middleware, validate_refresh_token_middleware},
    state::AppState,
};

pub fn router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(basic_auth_router(state.clone()))
        .merge(refresh_token_auth_router(state.clone()))
}

fn basic_auth_router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(login))
        .layer(middleware::from_fn_with_state(
            state,
            validate_basic_auth_middleware,
        ))
}

fn refresh_token_auth_router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(refresh))
        .routes(routes!(logout))
        .layer(middleware::from_fn_with_state(
            state,
            validate_refresh_token_middleware,
        ))
}
