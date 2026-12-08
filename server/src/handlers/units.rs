use axum::extract::State;

use crate::{
    error::AppResult,
    payloads::{Many, unit::UnitResponse},
    responses::{Get, error::ErrorResponse},
    routes::UNITS_PATH,
    state::AppState,
};

const UNITS_TAG: &str = "Units";

#[axum::debug_handler]
#[utoipa::path(
    get,
    path = UNITS_PATH,
    responses(
        (status = OK, body = Vec<UnitResponse>),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = UNITS_TAG,
)]
pub async fn get_units(State(state): State<AppState>) -> AppResult<Get<Many<UnitResponse>>> {
    let units = state.unit_service.find_units().await?;
    Ok(units.into())
}
