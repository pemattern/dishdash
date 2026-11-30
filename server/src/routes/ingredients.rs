use axum::routing::get;
use utoipa_axum::router::OpenApiRouter;

use crate::{handlers::ingredients::search_ingredients, routes::INGREDIENTS_PATH, state::AppState};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().route(INGREDIENTS_PATH, get(search_ingredients))
}
