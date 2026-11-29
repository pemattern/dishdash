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
            r#"WITH search_input AS (
                SELECT search_normalize($1) AS query
            ),
            matches AS (
                SELECT
                    i.code,
                    i.ingredient_category_code,
                    n.name,
                    n.name_plural,
                    n.name_normalized,
                    CASE
                        WHEN n.name_normalized = s.query THEN 1
                        WHEN n.name_normalized LIKE s.query || '%' THEN 2
                        ELSE 4
                    END AS match_priority,
                    similarity(n.name_normalized, s.query) AS similarity
                FROM ingredients i
                JOIN ingredient_names n
                    ON n.ingredient_code = i.code
                CROSS JOIN search_input s
                WHERE n.locale_code = $2
                  AND (
                      n.name_normalized = s.query
                      OR n.name_normalized LIKE s.query || '%'
                      OR n.name_normalized % s.query
                  )
            )
            SELECT
                code AS "code!",
                ingredient_category_code AS "ingredient_category_code!: IngredientCategoryCode",
                name AS "name!",
                name_plural AS "name_plural!"
            FROM matches
            GROUP BY
                code,
                ingredient_category_code,
                name,
                name_plural
            ORDER BY
                MIN(match_priority),
                MAX(similarity) DESC,
                name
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
