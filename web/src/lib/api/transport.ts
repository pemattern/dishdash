import { defaults } from './client';

export const setFetch = (impl: typeof fetch) => {
	defaults.fetch = impl;
};
