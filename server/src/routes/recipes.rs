use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    handlers::{
        recipe_ingredients::{
            __path_get_recipe_ingredients, __path_patch_recipe_ingredients,
            __path_post_recipe_ingredients, get_recipe_ingredients, patch_recipe_ingredients,
            post_recipe_ingredients,
        },
        recipes::{
            __path_delete_recipe, __path_get_all_recipes, __path_get_recipe, __path_patch_recipe,
            __path_post_recipe, delete_recipe, get_all_recipes, get_recipe, patch_recipe,
            post_recipe,
        },
    },
    state::AppState,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_all_recipes, post_recipe))
        .routes(routes!(get_recipe, patch_recipe, delete_recipe))
        .routes(routes!(
            get_recipe_ingredients,
            post_recipe_ingredients,
            patch_recipe_ingredients
        ))
}
