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
use utoipa::{
    Modify, PartialSchema,
    openapi::{
        ContactBuilder,
        security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme},
    },
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    error::{AppError, AppResult},
    middleware::{auth::validate_access_token_middleware, errors::handle_errors_middleware},
    requests::constants::LocaleCode,
    routes::data::data_router,
    state::AppState,
};

const API_PATH: &str = "/api";
const DATA_PATH: &str = "/data";
const DOCS_PATH: &str = "/docs";

const STATIC_ASSETS_PATH: &str = "web/build";
const INDEX_HTML: &str = "/index.html";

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

pub struct Mods;

impl Modify for Mods {
    fn modify(&self, open_api: &mut utoipa::openapi::OpenApi) {
        let components = open_api.components.get_or_insert_default();
        components
            .schemas
            .insert("LocaleCode".into(), LocaleCode::schema());

        components.add_security_scheme(
            "basic_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Basic)
                    .description(Some("Username and password"))
                    .build(),
            ),
        );
        components.add_security_scheme(
            "access_token",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
        components.add_security_scheme(
            "refresh_token",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("refresh_token"))),
        )
    }
}

pub fn app(state: AppState) -> Router {
    let (router, mut open_api) = OpenApiRouter::new()
        .merge(api_router(state.clone()))
        .merge(data_router())
        .fallback_service(web_service())
        .layer(
            ServiceBuilder::new()
                .layer(middleware::from_fn(handle_errors_middleware))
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
                .layer(compression_layer())
                .layer(timeout_layer()),
        )
        .with_state(state)
        .split_for_parts();
    open_api.info.title = "dishdash REST API".into();
    open_api.info.description = Some("REST API documentation for dishdash clients.".into());
    open_api.info.version = "0.1.0".into();
    open_api.info.contact = Some(
        ContactBuilder::new()
            .name(Some(String::from("Paul Mattern")))
            .email(None::<String>)
            .url(None::<String>)
            .extensions(None)
            .build(),
    );
    Mods.modify(&mut open_api);
    let json = open_api.to_pretty_json().unwrap();
    let _ = std::fs::write("server/data/openapi.json", json);
    let router = router
        .merge(SwaggerUi::new(DOCS_PATH).url("/data/openapi.json", open_api))
        .method_not_allowed_fallback(method_not_allowed_fallback);
    router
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
    Err(AppError::HttpMethod)
}
