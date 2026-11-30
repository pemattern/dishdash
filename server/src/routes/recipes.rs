use axum::routing::get;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    handlers::{
        recipe_ingredients::{
            get_recipe_ingredients, patch_recipe_ingredients, post_recipe_ingredients,
        },
        recipes::{delete_recipe, get_all_recipes, get_recipe, patch_recipe, post_recipe},
    },
    routes::{RECIPE_ID_PATH, RECIPE_INGREDIENTS_PATH, RECIPES_PATH},
    state::AppState,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route(RECIPES_PATH, get(get_all_recipes).post(post_recipe))
        .route(
            RECIPE_ID_PATH,
            get(get_recipe).patch(patch_recipe).delete(delete_recipe),
        )
        .route(
            RECIPE_INGREDIENTS_PATH,
            get(get_recipe_ingredients)
                .post(post_recipe_ingredients)
                .patch(patch_recipe_ingredients),
        )
}
