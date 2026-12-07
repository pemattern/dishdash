mod auth;
mod data;
mod ingredients;
mod recipes;
mod units;
mod users;

use std::time::Duration;

use axum::{
    Router,
    http::{Request, Response, StatusCode},
    middleware,
};
use const_format::concatcp;
use tower::ServiceBuilder;
use tower_http::{
    CompressionLevel,
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
    timeout::TimeoutLayer,
    trace::{DefaultOnFailure, TraceLayer},
};
use tracing::{Level, Span, info, info_span};
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    error::{AppError, AppResult},
    middleware::{auth::validate_access_token_middleware, errors::handle_errors_middleware},
    openapi::modify_open_api,
    responses::error::ErrorCode,
    routes::data::data_router,
    state::AppState,
};

const API_PATH: &str = "/api";
const DATA_PATH: &str = "/data";
const DOCS_PATH: &str = "/docs";
const AUTH_PATH: &str = concatcp!(API_PATH, "/auth");
pub const LOGIN_PATH: &str = concatcp!(AUTH_PATH, "/login");
pub const LOGOUT_PATH: &str = concatcp!(AUTH_PATH, "/logout");
pub const REFRESH_PATH: &str = concatcp!(AUTH_PATH, "/refresh");
pub const INGREDIENTS_PATH: &str = concatcp!(API_PATH, "/ingredients");
pub const RECIPES_PATH: &str = concatcp!(API_PATH, "/recipes");
pub const RECIPE_ID_PATH: &str = concatcp!(RECIPES_PATH, "/{recipe_id}");
pub const RECIPE_INGREDIENTS_PATH: &str = concatcp!(RECIPE_ID_PATH, "/ingredients");
pub const UNITS_PATH: &str = concatcp!(API_PATH, "/units");
pub const USERS_PATH: &str = concatcp!(API_PATH, "/users");
pub const ME_PATH: &str = concatcp!(USERS_PATH, "/me");
pub const USER_ID_PATH: &str = concatcp!(USERS_PATH, "/{user_id}");

const STATIC_ASSETS_PATH: &str = "web/build";
const INDEX_HTML: &str = "/index.html";

pub fn app(state: AppState) -> Router {
    let (router, mut open_api) = open_api_router(state).split_for_parts();
    modify_open_api(&mut open_api);
    let router = router
        .merge(SwaggerUi::new(DOCS_PATH).url("/data/openapi.json", open_api))
        .method_not_allowed_fallback(method_not_allowed_fallback);
    router
}

pub fn open_api_router(state: AppState) -> OpenApiRouter {
    OpenApiRouter::new()
        .merge(api_router(state.clone()))
        .merge(data_router())
        .fallback_service(web_service())
        .layer(
            ServiceBuilder::new()
                .layer(
                    // wicked return types require inlining this
                    TraceLayer::new_for_http()
                        .make_span_with(|request: &Request<_>| {
                            info_span!(
                                "request",
                                method = %request.method(),
                                path = %request.uri().path(),
                            )
                        })
                        .on_response(|response: &Response<_>, latency: Duration, span: &Span| {
                            info!(
                                parent: span,
                                status = %response.status(),
                                latency = ?latency,
                            );
                        })
                        .on_failure(DefaultOnFailure::new().level(Level::ERROR)),
                )
                .layer(middleware::from_fn(handle_errors_middleware))
                .layer(compression_layer())
                .layer(timeout_layer()),
        )
        .with_state(state)
}

fn compression_layer() -> CompressionLayer {
    CompressionLayer::new()
        .quality(CompressionLevel::Default)
        .br(true)
        .no_gzip()
        .no_deflate()
        .no_zstd()
}

fn timeout_layer() -> TimeoutLayer {
    // TODO: Timeout errors arent converted to AppErrors
    TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(5))
}

fn api_router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(auth::router(state.clone()))
        .merge(access_token_auth_router(state.clone()))
}

fn access_token_auth_router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(ingredients::router())
        .merge(recipes::router())
        .merge(units::router())
        .merge(users::router())
        .layer(middleware::from_fn_with_state(
            state,
            validate_access_token_middleware,
        ))
}

fn web_service() -> ServeDir<ServeFile> {
    // TODO: middleware that sets cache headers
    let index_html_path = format!("{}{}", STATIC_ASSETS_PATH, INDEX_HTML);
    ServeDir::new(STATIC_ASSETS_PATH).fallback(ServeFile::new(index_html_path))
}

async fn method_not_allowed_fallback() -> AppResult<()> {
    Err(AppError::new(ErrorCode::HttpMethod))
}
