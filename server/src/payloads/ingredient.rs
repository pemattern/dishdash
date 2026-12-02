use lib::Payload;

use crate::{models::IngredientSearch, types::IngredientCategoryCode};

#[allow(dead_code)]
#[derive(Payload)]
#[payload(read_only, from_model = IngredientSearch)]
struct IngredientPayload {
    pub code: String,
    pub ingredient_category_code: IngredientCategoryCode,
    pub name: String,
    pub name_plural: String,
}
