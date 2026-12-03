import { getUnits } from './api/client';
import type { Unit } from './types/base';

type AppState = {
	accessToken: string | null;
	units: Unit[] | null;
};

let state = $state<AppState>({
	accessToken: null,
	units: null
});

export const appState = {
	get accessToken() {
		return state.accessToken;
	},

	set accessToken(value) {
		state = {
			...state,
			accessToken: value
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
