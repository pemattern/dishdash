<script lang="ts">
	import { logout } from '#lib/api/client.ts';
	import { routes } from '#lib/const/routes.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import MasterSearch from './MasterSearch.svelte';

	async function tryLogout() {
		await logout();
		await goto(resolve(routes.login));
	}
</script>

<header class="flex flex-row pt-4 pr-4 pl-4">
	<div class="flex justify-center">
		<MasterSearch />
	</div>
	<div class="flex flex-1/4 justify-end">
		<button
			class="rounded-md px-4 py-2 text-dark-orange inset-ring inset-ring-light-orange hover:cursor-pointer hover:bg-off-white hover:inset-ring-orange"
			onclick={tryLogout}
		>
			{m.logout()}
		</button>
	</div>
</header>
