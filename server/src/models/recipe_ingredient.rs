use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::types::{LocaleCode, UnitCode, UnitSystemCode};

pub struct RecipeIngredientModel {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub recipe_id: Uuid,
    pub ingredient_code: String,
    pub locale_code: LocaleCode,
    pub unit_code: UnitCode,
    pub unit_system_code: UnitSystemCode,
    pub ingredient_name: String,
    pub position: i32,
    pub quantity: f32,
}
