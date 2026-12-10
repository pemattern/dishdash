/**
 * dishdash REST API
 * 0.1.0
 * DO NOT MODIFY - This file has been generated using oazapfts.
 * See https://www.npmjs.com/package/oazapfts
 */
import * as Oazapfts from "@oazapfts/runtime";
import * as QS from "@oazapfts/runtime/query";
export const defaults: Oazapfts.Defaults<Oazapfts.CustomHeaders> = {
    headers: {},
    baseUrl: "/"
};
const oazapfts = Oazapfts.runtime(defaults);
export const servers = {};
export type LoginResponse = {
    accessToken: string;
};
export type ErrorCode = "Internal" | "ResourceNotFound" | "HttpMethod" | "InvalidBasicAuth" | "MissingBasicAuth" | "InvalidAccessToken" | "MissingAccessToken" | "InvalidRefreshToken" | "MissingRefreshToken" | "ExpiredRefreshToken" | "MissingUuidPath" | "AlreadyExists" | "InvalidData" | "InvalidJsonSyntax" | "MissingJsonContentType" | "InvalidQueryParameter" | "UnsupportedImageFormat";
export type ErrorResponse = {
    detail?: string | null;
    errorCode: ErrorCode;
    instance?: string | null;
    status: number;
    title: string;
};
export type RefreshResponse = {
    accessToken: string;
};
export type LocaleCode = "de" | "en" | "es" | "fr" | "it" | "pt-BR";
export type IngredientCategoryCode = "baking-ingredients" | "canned-preserved" | "dairy-eggs" | "flavor-enhancer" | "fruits" | "grains-cereal" | "herbs-spices" | "legumes" | "liquids" | "meat" | "nuts-seeds" | "oils-fats" | "plant-based-proteins" | "sauces-condiments" | "seafood" | "sweeteners" | "vegetables";
export type IngredientResponse = {
    code: string;
    ingredientCategoryCode: IngredientCategoryCode;
    name: string;
    namePlural: string;
};
export type UnitCode = "piece" | "dozen" | "milligram" | "gram" | "kilogram" | "ounce" | "pound" | "milliliter" | "liter" | "teaspoon" | "tablespoon" | "fluid-ounce" | "cup" | "pint" | "quart" | "gallon";
export type UnitSystemCode = "universal" | "imperial" | "metric" | "us-customary";
export type RecipeIngredientResponse = {
    createdAt: string;
    ingredientCode: string;
    ingredientName: string;
    localeCode: LocaleCode;
    position: number;
    quantity: number;
    recipeId: string;
    unitCode: UnitCode;
    unitSystemCode: UnitSystemCode;
    updatedAt: string;
};
export type MealTypeCode = "breakfast" | "brunch" | "lunch" | "dinner" | "snack" | "dessert" | "appetizer" | "side-dish" | "drink";
export type RecipeResponse = {
    createdAt: string;
    durationMinutes: number;
    id: string;
    imageUrl: string | null;
    ingredients: RecipeIngredientResponse[];
    mealTypes: MealTypeCode[];
    name: string;
    updatedAt: string;
};
export type CreateRecipeIngredientRequest = {
    ingredientCode: string;
    ingredientName: string;
    localeCode: LocaleCode;
    position: number;
    quantity: number;
    unitCode: UnitCode;
    unitSystemCode: UnitSystemCode;
};
export type CreateRecipeRequest = {
    durationMinutes: number;
    imageData: string | null;
    ingredients: CreateRecipeIngredientRequest[];
    mealTypes: MealTypeCode[];
    name: string;
};
export type UpdateRecipeRequest = {
    durationMinutes?: number;
    imageData?: string | null;
    ingredients?: CreateRecipeIngredientRequest[];
    mealTypes?: MealTypeCode[];
    name?: string;
};
export type UpdateRecipeIngredientRequest = {
    ingredientCode?: string;
    ingredientName?: string;
    localeCode?: LocaleCode;
    position?: number;
    quantity?: number;
    unitCode?: UnitCode;
    unitSystemCode?: UnitSystemCode;
};
export type PhysicalQuantityCode = "count" | "mass" | "volume";
export type UnitResponse = {
    code: UnitCode;
    physicalQuantityCode: PhysicalQuantityCode;
    siFactor: number;
    "symbol": string;
    unitSystemCode: UnitSystemCode;
};
export type CreateUserRequest = {
    avatarData: string | null;
    email: string;
    name: string;
    password: string;
};
export type UserResponse = {
    avatarUrl: string | null;
    createdAt: string;
    email: string;
    id: string;
    name: string;
    updatedAt: string;
};
export type UpdateUserRequest = {
    avatarData?: string | null;
    email?: string;
    name?: string;
    password?: string;
};
/**
 * Login using email and password to receive an access token and a refresh token.
 */
export function login(opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: LoginResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/auth/login", {
        ...opts,
        method: "POST"
    }));
}
/**
 * Logout by removing the refresh token cookie.
 */
export function logout(opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 204;
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/auth/logout", {
        ...opts,
        method: "POST"
    }));
}
/**
 * Get a new refresh token using a valid refresh token.
 */
export function refresh(opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: RefreshResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/auth/refresh", {
        ...opts,
        method: "POST"
    }));
}
export function searchIngredients(q: string, { locale, limit }: {
    locale?: LocaleCode;
    limit?: number;
} = {}, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: IngredientResponse[];
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/ingredients${QS.query(QS.explode({
        q,
        locale,
        limit
    }))}`, {
        ...opts
    }));
}
export function getAllRecipes(opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: RecipeResponse[];
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/recipes", {
        ...opts
    }));
}
export function postRecipe(createRecipeRequest: CreateRecipeRequest, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 201;
        data: RecipeResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/recipes", oazapfts.json({
        ...opts,
        method: "POST",
        body: createRecipeRequest
    })));
}
export function getRecipe(recipeId: string, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: RecipeResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/recipes/${encodeURIComponent(recipeId)}`, {
        ...opts
    }));
}
export function deleteRecipe(recipeId: string, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 204;
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/recipes/${encodeURIComponent(recipeId)}`, {
        ...opts,
        method: "DELETE"
    }));
}
export function patchRecipe(recipeId: string, updateRecipeRequest: UpdateRecipeRequest, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: RecipeResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/recipes/${encodeURIComponent(recipeId)}`, oazapfts.json({
        ...opts,
        method: "PATCH",
        body: updateRecipeRequest
    })));
}
export function getRecipeIngredients(recipeId: string, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: RecipeIngredientResponse[];
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/recipes/${encodeURIComponent(recipeId)}/ingredients`, {
        ...opts
    }));
}
export function postRecipeIngredients(recipeId: string, body: CreateRecipeIngredientRequest[], opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 201;
        data: RecipeIngredientResponse[];
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/recipes/${encodeURIComponent(recipeId)}/ingredients`, oazapfts.json({
        ...opts,
        method: "POST",
        body
    })));
}
export function patchRecipeIngredients(recipeId: string, body: UpdateRecipeIngredientRequest[], opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 201;
        data: RecipeIngredientResponse[];
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/recipes/${encodeURIComponent(recipeId)}/ingredients`, oazapfts.json({
        ...opts,
        method: "PATCH",
        body
    })));
}
export function getUnits(opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: UnitResponse[];
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/units", {
        ...opts
    }));
}
export function postUser(createUserRequest: CreateUserRequest, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 201;
        data: UserResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/users", oazapfts.json({
        ...opts,
        method: "POST",
        body: createUserRequest
    })));
}
export function getMe(opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: UserResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>("/api/users/me", {
        ...opts
    }));
}
export function getUser(userId: string, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: UserResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/users/${encodeURIComponent(userId)}`, {
        ...opts
    }));
}
export function deleteUser(userId: string, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 204;
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/users/${encodeURIComponent(userId)}`, {
        ...opts,
        method: "DELETE"
    }));
}
export function patchUser(userId: string, updateUserRequest: UpdateUserRequest, opts?: Oazapfts.RequestOpts) {
    return oazapfts.ok(oazapfts.fetchJson<{
        status: 200;
        data: UserResponse;
    } | {
        status: number;
        data: ErrorResponse;
    }>(`/api/users/${encodeURIComponent(userId)}`, oazapfts.json({
        ...opts,
        method: "PATCH",
        body: updateUserRequest
    })));
}
