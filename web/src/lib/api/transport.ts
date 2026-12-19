import { appState } from '#lib/state.svelte.ts';
import { defaults } from './client';

export const setFetch = (impl: typeof fetch) => {
	defaults.fetch = async (input, init) => {
		const headers = new Headers(init?.headers);

		if (!headers.has('Authorization')) {
			const authState = appState.auth;
			if (authState) {
				headers.set('Authorization', `Bearer ${authState.accessToken}`);
			}
		}

		const response = await impl(input, {
			...init,
			headers
		});

		if (response.status >= 400 && response.status < 500) {
			await handleClientError(response.clone());
		} else if (response.status >= 500) {
			await handleServerError(response.clone());
		}

		return response;
	};
};

async function handleClientError(response: Response) {
	switch (response.status) {
		case 401:
			break;
		case 403:
			break;
		case 422:
			break;
		default:
			break;
	}
}

async function handleServerError(response: Response) {
	console.error('Server error:', response.status);
	const body = await response.json().catch(() => null);
	console.error(body);
}
