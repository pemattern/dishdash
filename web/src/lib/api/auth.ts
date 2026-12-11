import { routes } from '#lib/const/routes.ts';
import { appState } from '#lib/state.svelte.ts';
import { resolve } from '$app/paths';
import { redirect } from '@sveltejs/kit';
import { refresh, type LoginResponse } from './client';

let refreshPromise: Promise<LoginResponse> | null = null;

export async function ensureAuthenticated() {
	if (appState.auth && appState.auth.expiresAt < Date.now()) return;
	try {
		refreshPromise ??= refresh().finally(() => {
			refreshPromise = null;
		});
		const loginResponse = await refreshPromise;
		appState.auth = {
			accessToken: loginResponse.accessToken,
			expiresAt: new Date().getTime() + loginResponse.expiresIn
		};
	} catch {
		appState.auth = null;
		redirect(303, resolve(routes.login));
	}
}
