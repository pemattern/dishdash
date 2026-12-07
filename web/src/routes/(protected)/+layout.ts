import { ensureAuthenticated } from '#lib/api/auth.ts';
import { appState } from '#lib/state.svelte.ts';

export const load = async () => {
	await ensureAuthenticated();
	await appState.init();
};
