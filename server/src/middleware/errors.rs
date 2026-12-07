use std::sync::Arc;

use axum::{
    body::Body,
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    error::{AppError, AppResult},
    responses::error::ErrorResponse,
};

#[axum::debug_middleware]
pub async fn handle_errors_middleware(request: Request, next: Next) -> AppResult<Response<Body>> {
    let uri = request.uri().clone();
    let mut response = next.run(request).await;
    let extensions = response.extensions();
    if let Some(app_error) = extensions.get::<Arc<AppError>>() {
        if let Some(inner) = app_error.inner.as_deref() {
            log::error!("Critical server error: {:#?}", inner);
        }
        let error_response = ErrorResponse::from((**app_error).clone()).instance(uri);
        response = error_response.into_response();
    }
    Ok(response)
}
