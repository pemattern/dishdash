import { getAllRecipes } from '#lib/api/client.ts';

export async function load() {
	try {
		const recipes = await getAllRecipes();
		return { recipes };
	} catch (error) {
		console.log(JSON.stringify(error, null, 2));
	}
}
