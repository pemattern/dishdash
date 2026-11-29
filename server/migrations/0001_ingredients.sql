CREATE TYPE ingredient_category_code AS ENUM (
    'baking-ingredients',
    'canned-preserved',
    'dairy-eggs',
    'flavor-enhancer',
    'fruits',
    'grains-cereal',
    'herbs-spices',
    'legumes',
    'liquids',
    'meat',
    'nuts-seeds',
    'oils-fats',
    'plant-based-proteins',
    'sauces-condiments',
    'seafood',
    'sweeteners',
    'vegetables'
);

CREATE TABLE ingredients (
    code TEXT PRIMARY KEY,
    ingredient_category_code ingredient_category_code NOT NULL
);

CREATE TABLE ingredient_names (
    ingredient_code TEXT NOT NULL REFERENCES ingredients(code),
    locale_code locale_code NOT NULL,
    name TEXT NOT NULL,
    name_plural TEXT NOT NULL,
    name_normalized TEXT NOT NULL,
    PRIMARY KEY (ingredient_code, locale_code, name)
);

CREATE INDEX ingredient_names_normalized_index
ON ingredient_names (
    locale_code,
    name_normalized
);

CREATE INDEX ingredient_names_prefix_index
ON ingredient_names (locale_code, name_normalized text_pattern_ops);

CREATE INDEX ingredient_names_trgm_index
ON ingredient_names
USING GIN (name_normalized gin_trgm_ops);
