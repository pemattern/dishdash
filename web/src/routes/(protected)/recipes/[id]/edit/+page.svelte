<script lang="ts">
	import RecipeForm from '#lib/components/forms/RecipeForm.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<RecipeForm initial={data.recipe} />
