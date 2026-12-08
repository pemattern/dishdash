use axum::extract::State;
use uuid::Uuid;

use crate::{
    error::AppResult,
    payloads::{
        Many,
        recipe_ingredient::{
            CreateRecipeIngredientRequest, RecipeIngredientResponse, UpdateRecipeIngredientRequest,
        },
    },
    requests::{app_path::AppPath, validated_json::ValidatedJson},
    responses::{
        error::ErrorResponse,
        {Get, Patch, Post},
    },
    routes::RECIPE_INGREDIENTS_PATH,
    state::AppState,
};

const RECIPE_INGREDIENTS_TAG: &str = "Recipe Ingredients";

#[axum::debug_handler]
#[utoipa::path(
    get,
    path = RECIPE_INGREDIENTS_PATH,
    params(("recipe_id" = Uuid, Path, description = "Recipe UUID")),
    responses(
        (status = OK, body = Vec<RecipeIngredientResponse>),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = RECIPE_INGREDIENTS_TAG,
)]
pub async fn get_recipe_ingredients(
    State(state): State<AppState>,
    AppPath(recipe_id): AppPath<Uuid>,
) -> AppResult<Get<Many<RecipeIngredientResponse>>> {
    let recipe_ingredients = state
        .recipe_service
        .find_recipe_ingredients_by_recipe_id(recipe_id)
        .await?;
    Ok(recipe_ingredients.into())
}

#[axum::debug_handler]
#[utoipa::path(
    post,
    path = RECIPE_INGREDIENTS_PATH,
    params(("recipe_id" = Uuid, Path, description = "Recipe UUID")),
    request_body = Vec<CreateRecipeIngredientRequest>,
    responses(
        (status = CREATED, body = Vec<RecipeIngredientResponse>),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = RECIPE_INGREDIENTS_TAG,
)]
pub async fn post_recipe_ingredients(
    State(state): State<AppState>,
    AppPath(recipe_id): AppPath<Uuid>,
    ValidatedJson(recipe_ingredients): ValidatedJson<Vec<CreateRecipeIngredientRequest>>,
) -> AppResult<Post<Many<RecipeIngredientResponse>>> {
    dbg!(&recipe_ingredients);
    let recipe_ingredients = state
        .recipe_service
        .create_recipe_ingredients(recipe_id, recipe_ingredients)
        .await?;
    Ok(recipe_ingredients.into())
}

#[axum::debug_handler]
#[utoipa::path(
    patch,
    path = RECIPE_INGREDIENTS_PATH,
    params(("recipe_id" = Uuid, Path, description = "Recipe UUID")),
    request_body = Vec<UpdateRecipeIngredientRequest>,
    responses(
        (status = CREATED, body = Vec<RecipeIngredientResponse>),
        (status = "default", body = ErrorResponse)
    ),
    security(("access_token" = [])),
    tag = RECIPE_INGREDIENTS_TAG,
)]
pub async fn patch_recipe_ingredients(
    State(state): State<AppState>,
    AppPath(recipe_id): AppPath<Uuid>,
    ValidatedJson(recipe_ingredients): ValidatedJson<Vec<UpdateRecipeIngredientRequest>>,
) -> AppResult<Patch<Many<RecipeIngredientResponse>>> {
    let recipe_ingredients = state
        .recipe_service
        .update_recipe_ingredients(recipe_id, recipe_ingredients)
        .await?;
    Ok(recipe_ingredients.into())
}
