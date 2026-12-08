use axum::extract::State;

use crate::{
    error::AppResult,
    payloads::{Many, ingredient::IngredientResponse},
    requests::search_query::SearchQuery,
    responses::{Get, error::ErrorResponse},
    routes::INGREDIENTS_PATH,
    state::AppState,
};

const INGREDIENTS_TAG: &str = "Ingredients";

#[axum::debug_handler]
#[utoipa::path(
    get,
    path = INGREDIENTS_PATH,
    params(SearchQuery),
    responses(
        (status = OK, body = Vec<IngredientResponse>),
        (status = "default", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = INGREDIENTS_TAG,
)]
pub async fn search_ingredients(
    State(state): State<AppState>,
    search_query: SearchQuery,
) -> AppResult<Get<Many<IngredientResponse>>> {
    let ingredients = state
        .ingredient_service
        .search_ingredients(search_query)
        .await?;
    Ok(ingredients.into())
}
