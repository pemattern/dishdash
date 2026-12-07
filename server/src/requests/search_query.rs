use axum::{
    extract::{FromRequestParts, Query, rejection::QueryRejection},
    http::request::Parts,
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{error::AppError, responses::error::ErrorCode, types::LocaleCode};

fn default_locale() -> LocaleCode {
    LocaleCode::En
}

fn default_limit() -> i64 {
    10
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    pub q: String,
    #[serde(default = "default_locale", rename = "locale")]
    #[param(required = false, rename = "locale")]
    pub locale_code: LocaleCode,
    #[serde(default = "default_limit")]
    #[param(required = false)]
    pub limit: i64,
}

impl<S> FromRequestParts<S> for SearchQuery
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let query = Query::<Self>::from_request_parts(parts, state)
            .await
            .map_err(AppError::from)?;
        Ok(query.0)
    }
}

impl From<QueryRejection> for AppError {
    fn from(error: QueryRejection) -> Self {
        match error {
            QueryRejection::FailedToDeserializeQueryString(_error) => {
                AppError::new(ErrorCode::InvalidQueryParameter)
            }
            _ => unreachable!(),
        }
    }
}
