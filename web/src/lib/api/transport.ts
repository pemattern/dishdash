import { appState } from '#lib/state.svelte.ts';
import { defaults } from './client';

export const setFetch = (impl: typeof fetch) => {
	defaults.fetch = async (input, init) => {
		const headers = new Headers(init?.headers);

		if (!headers.has('Authorization')) {
			const token = appState.accessToken;
			if (token) {
				headers.set('Authorization', `Bearer ${token}`);
			}
		}

		return impl(input, {
			...init,
			headers
		});
	};
};
