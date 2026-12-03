CREATE TABLE recipes (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    name TEXT NOT NULL,
    duration_minutes INTEGER NOT NULL CHECK (duration_minutes >= 0),
    image_url TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TRIGGER update_recipes_updated_at
    BEFORE UPDATE ON recipes
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE meal_types (
    code TEXT PRIMARY KEY
);

CREATE TYPE meal_type_code AS ENUM (
    'breakfast',
    'brunch',
    'lunch',
    'dinner',
    'snack',
    'dessert',
    'appetizer',
    'side-dish',
    'drink'
);

CREATE TABLE recipe_meal_types (
    recipe_id UUID NOT NULL REFERENCES recipes(id) ON DELETE CASCADE,
    meal_type_code meal_type_code NOT NULL,

    PRIMARY KEY (recipe_id, meal_type_code)
);

CREATE INDEX recipe_meal_types_meal_type_code_index
    ON recipe_meal_types(meal_type_code);

CREATE TABLE recipe_ingredients (
    recipe_id UUID NOT NULL REFERENCES recipes(id) ON DELETE CASCADE,
    ingredient_code TEXT NOT NULL REFERENCES ingredients(code) ON DELETE RESTRICT,
    locale_code locale_code NOT NULL,
    unit_code unit_code NOT NULL,
    unit_system_code unit_system_code NOT NULL,
    ingredient_name TEXT NOT NULL,
    position INT NOT NULL CHECK (position >= 0),
    quantity REAL NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (recipe_id, ingredient_code),
    CONSTRAINT recipe_ingredient_recipe_id_position_unique
        UNIQUE (recipe_id, position)
        DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (unit_code, unit_system_code) REFERENCES units (code, unit_system_code),
    FOREIGN KEY (ingredient_code, locale_code, ingredient_name) REFERENCES ingredient_names (ingredient_code, locale_code, name)
);

CREATE TRIGGER update_recipe_ingredients_updated_at
    BEFORE UPDATE ON recipe_ingredients
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE recipe_action_categories (
    code TEXT PRIMARY KEY
);

INSERT INTO recipe_action_categories (code)
VALUES
    ('prepare'),
    ('combine'),
    ('process'),
    ('heat'),
    ('cool'),
    ('serve');

CREATE TABLE recipe_actions (
    code TEXT PRIMARY KEY,
    recipe_action_category_code TEXT NOT NULL REFERENCES recipe_action_categories(code)
);

CREATE TABLE recipe_action_translations (
    recipe_action_code TEXT NOT NULL REFERENCES recipe_actions(code),
    locale_code locale_code NOT NULL,
    instructions TEXT NOT NULL,
    UNIQUE (recipe_action_code, locale_code)
);

CREATE TABLE recipe_steps (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    recipe_id UUID NOT NULL REFERENCES recipes(id),
    recipe_action_code TEXT NOT NULL REFERENCES recipe_actions(code),
    position INT NOT NULL CHECK (position >= 0),
    parameters JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT recipe_step_recipe_id_position_unique
        UNIQUE (recipe_id, position)
        DEFERRABLE INITIALLY DEFERRED
);

CREATE TRIGGER update_recipe_steps_updated_at
    BEFORE UPDATE ON recipe_steps
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
