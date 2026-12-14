<script lang="ts">
	import {
		patchRecipe,
		postRecipe,
		type CreateRecipeIngredientRequest,
		type CreateRecipeRequest,
		type MealTypeCode,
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

	let name: string = $state(untrack(() => recipe?.name) ?? '');
	let imageData: string | null = $state(null);
	let durationMinutes = $state(untrack(() => recipe?.durationMinutes) ?? undefined);
	let durationMinutesString: string = $state(
		untrack(() => recipe?.durationMinutes.toString()) ?? ''
	);
	let mealTypes: MealTypeCode[] = $state(untrack(() => recipe?.mealTypes) ?? []);
	let ingredients: CreateRecipeIngredientRequest[] = $state(
		untrack(() => recipe?.ingredients) ?? []
	);

	$effect(() => {
		let value = parseInt(durationMinutesString);
		if (!isNaN(value)) {
			durationMinutes = value;
		}
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		let recipeId = recipe?.id;
		if (recipe) {
			await handleUpdate();
		} else {
			recipeId = await handleCreate();
		}
		if (recipeId) {
			await goto(resolve(routes.recipe, { id: recipeId }));
		}
	}

	async function handleCreate() {
		if (!durationMinutes) {
			return;
		}
		const createRecipeRequest: CreateRecipeRequest = {
			name,
			imageData,
			durationMinutes,
			mealTypes,
			ingredients
		};
		try {
			const recipeResponse = await postRecipe(createRecipeRequest);
			return recipeResponse.id;
		} catch (err) {
			console.log(err);
		}
	}

	async function handleUpdate() {
		if (!recipe) {
			return;
		}
		const updateRecipeRequest: UpdateRecipeRequest = {
			name,
			imageData,
			durationMinutes,
			mealTypes,
			ingredients
		};
		try {
			const recipeResponse = await patchRecipe(recipe.id, updateRecipeRequest);
			return recipeResponse.id;
		} catch (err) {
			console.log(err);
		}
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
			imageData = await fileToBase64(file);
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
					bind:value={name}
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
				<MealTypeSelector required={true} label={m.selectMealTypes()} bind:selected={mealTypes} />
			</div>
			<div class="min-w-0 flex-1">
				<ImageUpload label={m.uploadCoverPhoto()} onUpload={handleUpload} url={initial?.imageUrl} />
			</div>
		</div>
		<IngredientsEditor bind:value={ingredients} />
		<button
			type="submit"
			disabled={!name || !durationMinutes || !mealTypes || !ingredients}
			class="hover: cursor-pointer rounded-xl bg-off-white p-4 font-medium text-orange"
			>{m.save()}</button
		>
	</form>
</div>
