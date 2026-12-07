import { routes } from '#lib/const/routes.ts';
import { appState } from '#lib/state.svelte.ts';
import { resolve } from '$app/paths';
import { redirect } from '@sveltejs/kit';
import { refresh, type RefreshResponse } from './client';

let refreshPromise: Promise<RefreshResponse> | null = null;

export async function ensureAuthenticated() {
	// TODO: handle expiry
	if (appState.accessToken) return;
	try {
		refreshPromise ??= refresh().finally(() => {
			refreshPromise = null;
		});
		const response = await refreshPromise;
		appState.accessToken = response.accessToken;
	} catch {
		appState.accessToken = null;
		redirect(303, resolve(routes.login));
	}
}
