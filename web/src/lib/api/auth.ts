import { appState } from '#lib/state.svelte.ts';
import { refresh, type RefreshResponse } from './client';

let refreshPromise: Promise<RefreshResponse> | null = null;

export async function ensureAuthenticated() {
	if (!appState.accessToken) {
		refreshPromise ??= refresh().finally(() => {
			refreshPromise = null;
		});
		await refreshPromise;
	}

	if (!appState.accessToken) {
		throw new Error('Unauthorized');
	}
}
