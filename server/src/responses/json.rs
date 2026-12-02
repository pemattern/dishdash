use axum::{
    body::Body,
    http::{Response, StatusCode, header},
    response::IntoResponse,
};
use serde::Serialize;

use crate::error::AppError;

pub struct PrettyJson<T>(pub T);

impl<T> IntoResponse for PrettyJson<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response<Body> {
        match serde_json::to_string_pretty(&self.0) {
            Ok(body) => {
                match Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                {
                    Ok(response) => response,
                    Err(err) => AppError::from(err).into_response(),
                }
            }
            Err(err) => AppError::from(err).into_response(),
        }
    }
}
