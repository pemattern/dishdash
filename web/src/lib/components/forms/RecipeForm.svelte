<script lang="ts">
	import {
		patchRecipe,
		postRecipe,
		type CreateRecipeRequest,
		type RecipeResponse,
		type UpdateRecipeRequest
	} from '#lib/api/client.ts';
	import ImageUpload from '#lib/components/ImageUpload.svelte';
	import IngredientsEditor from '#lib/components/IngredientsEditor.svelte';
	import Input from '#lib/components/Input.svelte';
	import MealTypeSelector from '#lib/components/MealTypeSelector.svelte';
	import { routes } from '#lib/const/routes.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { untrack } from 'svelte';

	type Props = {
		initial?: RecipeResponse;
	};

	let { initial }: Props = $props();

	let empty: CreateRecipeRequest = {
		name: '',
		durationMinutes: 0,
		imageData: null,
		mealTypes: [],
		ingredients: []
	};

	function responseToCreateRequest(response?: RecipeResponse) {
		if (!response) {
			return undefined;
		}
		return {
			...response,
			imageData: null
		} as CreateRecipeRequest;
	}

	let baseline = $state.raw<CreateRecipeRequest>(
		untrack(() => $state.snapshot(responseToCreateRequest(initial) ?? empty))
	);

	let recipe = $state<CreateRecipeRequest>(untrack(() => ({ ...baseline })));

	let durationMinutesString: string = $state(
		untrack(() => recipe?.durationMinutes.toString()) ?? ''
	);

	$effect(() => {
		let value = parseInt(durationMinutesString);
		if (!isNaN(value)) {
			recipe.durationMinutes = value;
		}
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		let recipeId = initial?.id;
		if (initial) {
			await handleUpdate();
		} else {
			recipeId = await handleCreate();
		}
		if (recipeId) {
			await goto(resolve(routes.recipe, { id: recipeId }));
		}
	}

	async function handleCreate() {
		try {
			const recipeResponse = await postRecipe(recipe);
			return recipeResponse.id;
		} catch (err) {
			console.log(err);
		}
	}

	async function handleUpdate() {
		if (!initial) {
			return;
		}
		const dirtyFields = getDirtyFields(recipe, baseline);
		if (Object.keys(dirtyFields).length === 0) {
			return initial.id;
		}
		const updateRecipeRequest: UpdateRecipeRequest = dirtyFields;
		try {
			const recipeResponse = await patchRecipe(initial.id, updateRecipeRequest);
			return recipeResponse.id;
		} catch (err) {
			console.log(err);
		}
	}

	function getDirtyFields<T extends Record<string, unknown>>(current: T, original: T): Partial<T> {
		const dirtyFields: Partial<T> = {};
		for (const key of Object.keys(current) as (keyof T)[]) {
			const currentValue = current[key];
			const originalValue = original[key];
			const isEqual =
				typeof currentValue === 'object' && currentValue !== null
					? JSON.stringify(currentValue) === JSON.stringify(originalValue)
					: Object.is(currentValue, originalValue);
			if (!isEqual) {
				dirtyFields[key] = currentValue;
			}
		}
		return dirtyFields;
	}

	async function fileToBase64(file: File): Promise<string> {
		return new Promise((resolve, reject) => {
			const reader = new FileReader();
			reader.onload = () => {
				const result = reader.result as string;
				resolve(result);
			};
			reader.onerror = () => reject(reader.error);
			reader.readAsDataURL(file);
		});
	}

	async function handleUpload(file: File) {
		try {
			recipe.imageData = await fileToBase64(file);
		} catch (error) {
			console.error('Image conversion failed:', error);
		}
	}
</script>

<div class="mx-auto w-full max-w-5xl px-4 py-6 font-sans sm:px-6">
	<form class="flex flex-col gap-8" onsubmit={handleSubmit}>
		<div class="flex flex-row gap-8">
			<div class="flex min-w-0 flex-1 flex-col gap-8">
				<Input
					bind:value={recipe.name}
					name="name"
					type="text"
					required={true}
					autofocus
					label={m.title()}
					placeholder="Oven veggies"
				/>
				<Input
					bind:value={durationMinutesString}
					name="durationMinutesInput"
					type="number"
					required={true}
					label={m.preparationTime()}
					step="5"
					placeholder="25"
				/>
				<MealTypeSelector
					required={true}
					label={m.selectMealTypes()}
					bind:selected={recipe.mealTypes}
				/>
			</div>
			<div class="min-w-0 flex-1">
				<ImageUpload label={m.uploadCoverPhoto()} onUpload={handleUpload} url={initial?.imageUrl} />
			</div>
		</div>
		<IngredientsEditor bind:value={recipe.ingredients} />
		<button
			type="submit"
			disabled={!recipe.name || !recipe.durationMinutes || !recipe.mealTypes || !recipe.ingredients}
			class="hover: cursor-pointer rounded-xl bg-off-white p-4 font-medium text-orange"
			>{m.save()}</button
		>
	</form>
</div>
