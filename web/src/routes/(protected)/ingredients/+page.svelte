<script lang="ts">
	import { getMe, type UserResponse } from '#lib/api/client.ts';
	import { onMount } from 'svelte';

	let user = $state<UserResponse>();

	onMount(async () => {
		user = await getMe();
	});
</script>

<p>Ingredients</p>
<p>{user?.email}</p>
