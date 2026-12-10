import { ensureAuthenticated } from '#lib/api/auth.js';
import { getRecipe } from '#lib/api/client.js';

export async function load({ params }) {
	try {
		await ensureAuthenticated();
		const recipe = await getRecipe(params.id);
		return { recipe };
	} catch (error) {
		console.log(JSON.stringify(error, null, 2));
	}
}
