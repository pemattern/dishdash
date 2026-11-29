use axum::routing::get;
use utoipa_axum::router::OpenApiRouter;

use crate::{handlers::units::get_units, routes::EMPTY_PATH, state::AppState};

const UNITS_PATH: &str = "/units";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        UNITS_PATH,
        OpenApiRouter::new().route(EMPTY_PATH, get(get_units)),
    )
}
