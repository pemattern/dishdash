use uuid::Uuid;

use crate::types::MealTypeCode;

pub struct RecipeMealTypeModel {
    pub recipe_id: Uuid,
    pub meal_type_code: MealTypeCode,
}
