use sqlx::PgExecutor;

use crate::{
    error::AppResult,
    models::{IngredientModel, IngredientSearch},
    requests::{
        constants::{IngredientCategoryCode, LocaleCode},
        search_query::SearchQuery,
    },
};

pub struct Ingredients;

impl Ingredients {
    pub async fn select_all<'a>(executor: impl PgExecutor<'a>) -> AppResult<Vec<IngredientModel>> {
        let ingredients = sqlx::query_as!(
            IngredientModel,
            r#"SELECT
                code,
                ingredient_category_code AS "ingredient_category_code: IngredientCategoryCode"
            FROM ingredients;"#
        )
        .fetch_all(executor)
        .await?;
        Ok(ingredients)
    }

    pub async fn search<'a>(
        executor: impl PgExecutor<'a>,
        search_query: SearchQuery,
    ) -> AppResult<Vec<IngredientSearch>> {
        let ingredients = sqlx::query_as!(
            IngredientSearch,
            r#"SELECT
                i.code AS "code!",
                i.ingredient_category_code AS "ingredient_category_code!: IngredientCategoryCode",
                n.name AS "name!",
                n.name_plural AS "name_plural!"
            FROM ingredients i
            JOIN ingredient_names n
                ON n.ingredient_code = i.code
            WHERE n.locale_code = $2
              AND (
                  n.name_normalized = search_normalize($1)
                  OR n.name_normalized LIKE search_normalize($1) || '%'
                  OR n.name_normalized % search_normalize($1)
              )
            ORDER BY
                CASE
                    WHEN n.name_normalized = search_normalize($1) THEN 1
                    WHEN n.name_normalized LIKE search_normalize($1) || '%' THEN 2
                    ELSE 4
                END,
                similarity(n.name_normalized, search_normalize($1)) DESC,
                n.name
            LIMIT $3;"#,
            search_query.q,
            search_query.locale_code as LocaleCode,
            search_query.limit,
        )
        .fetch_all(executor)
        .await?;
        Ok(ingredients)
    }
}
