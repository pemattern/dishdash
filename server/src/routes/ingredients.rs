use axum::routing::{get, post};
use utoipa_axum::router::OpenApiRouter;

use crate::{
    handlers::{
        ingredients::search_ingredients,
        recipe_ingredients::{
            delete_recipe_ingredient, get_recipe_ingredients, patch_recipe_ingredient,
            patch_recipe_ingredients, post_recipe_ingredient, post_recipe_ingredients,
        },
    },
    routes::EMPTY_PATH,
    state::AppState,
};

const INGREDIENTS_PATH: &str = "/ingredients";
const INGREDIENT_CODE_PATH: &str = "/{ingredient_code}";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        INGREDIENTS_PATH,
        OpenApiRouter::new().route(EMPTY_PATH, get(search_ingredients)),
    )
}

pub fn recipe_ingredients_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        INGREDIENTS_PATH,
        OpenApiRouter::new()
            .route(
                EMPTY_PATH,
                get(get_recipe_ingredients)
                    .post(post_recipe_ingredients)
                    .patch(patch_recipe_ingredients),
            )
            .route(
                INGREDIENT_CODE_PATH,
                post(post_recipe_ingredient)
                    .patch(patch_recipe_ingredient)
                    .delete(delete_recipe_ingredient),
            ),
    )
}
