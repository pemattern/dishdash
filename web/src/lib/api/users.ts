import type { UserResponse } from '$bindings';
import { methods } from './client';

const usersPath = '/users';

export const users = {
	me: () => methods.get<UserResponse>(`${usersPath}/me`)
};
