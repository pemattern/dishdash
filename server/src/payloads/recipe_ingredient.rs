use chrono::{DateTime, Utc};
use lib::Payload;
use uuid::Uuid;

use crate::{
    models::RecipeIngredientModel,
    types::{LocaleCode, UnitCode, UnitSystemCode},
};

#[allow(dead_code)]
#[derive(Payload)]
#[payload(from_model = RecipeIngredientModel)]
pub struct RecipeIngredientPayload {
    #[payload(read_only)]
    pub created_at: DateTime<Utc>,
    #[payload(read_only)]
    pub updated_at: DateTime<Utc>,
    #[payload(read_only)]
    pub recipe_id: Uuid,
    pub ingredient_code: String,
    pub locale_code: LocaleCode,
    pub unit_code: UnitCode,
    pub unit_system_code: UnitSystemCode,
    pub ingredient_name: String,
    pub position: i32,
    pub quantity: f32,
}
