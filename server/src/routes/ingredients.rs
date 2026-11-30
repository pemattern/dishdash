use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    handlers::ingredients::{__path_search_ingredients, search_ingredients},
    state::AppState,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(search_ingredients))
}
