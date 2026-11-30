use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    handlers::units::{__path_get_units, get_units},
    state::AppState,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_units))
}
