import { getUnits } from './api/client';
import type { Unit } from './types/base';

type AppState = {
	auth: AuthState | null;
	units: Unit[] | null;
};

type AuthState = {
	accessToken: string;
	expiresAt: number;
};

let state = $state<AppState>({
	auth: null,
	units: null
});

export const appState = {
	get auth() {
		return state.auth;
	},

	set auth(value) {
		state = {
			...state,
			auth: value
		};
	},

	get units() {
		if (!state.units) {
			throw new Error('not laoded');
		}
		return state.units;
	},

	async init() {
		const units = await getUnits();
		state = {
			...state,
			units
		};
	}
};
