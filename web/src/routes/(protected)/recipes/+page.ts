import { ensureAuthenticated } from '#lib/api/auth.ts';
import { getAllRecipes } from '#lib/api/client.ts';

export async function load() {
	try {
		await ensureAuthenticated();
		const recipes = await getAllRecipes();
		return { recipes };
	} catch (error) {
		console.log(JSON.stringify(error, null, 2));
	}
}
