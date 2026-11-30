use axum::routing::get;
use utoipa_axum::router::OpenApiRouter;

use crate::{handlers::units::get_units, routes::UNITS_PATH, state::AppState};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().route(UNITS_PATH, get(get_units))
}
