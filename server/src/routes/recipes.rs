use axum::routing::get;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    handlers::recipes::{delete_recipe, get_all_recipes, get_recipe, patch_recipe, post_recipe},
    routes::{EMPTY_PATH, ingredients::recipe_ingredients_router},
    state::AppState,
};

const RECIPES_PATH: &str = "/recipes";
const RECIPE_ID_PATH: &str = "/{recipe_id}";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        RECIPES_PATH,
        OpenApiRouter::new()
            .route(EMPTY_PATH, get(get_all_recipes).post(post_recipe))
            .nest(
                RECIPE_ID_PATH,
                OpenApiRouter::new()
                    .route(
                        EMPTY_PATH,
                        get(get_recipe).patch(patch_recipe).delete(delete_recipe),
                    )
                    .merge(recipe_ingredients_router()),
            ),
    )
}
