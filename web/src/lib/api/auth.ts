import { appState } from '#lib/state.svelte.ts';
import { refresh, type RefreshResponse } from './client';

let refreshPromise: Promise<RefreshResponse> | null = null;

export async function ensureAuthenticated() {
	if (!appState.accessToken) {
		refreshPromise ??= refresh().finally(() => {
			refreshPromise = null;
		});
		const response = await refreshPromise;
		appState.accessToken = response.accessToken;
		return;
	}

	if (!appState.accessToken) {
		throw new Error('Unauthorized');
	}
}
