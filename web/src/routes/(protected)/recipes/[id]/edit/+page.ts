import { ensureAuthenticated } from '#lib/api/auth.js';
import { getRecipe, getRecipeIngredients } from '#lib/api/client.js';

export async function load({ params }) {
	try {
		await ensureAuthenticated();
		const [recipe, ingredients] = await Promise.all([
			getRecipe(params.id),
			getRecipeIngredients(params.id)
		]);
		return { recipe, ingredients };
	} catch (error) {
		console.log(JSON.stringify(error, null, 2));
	}
}
