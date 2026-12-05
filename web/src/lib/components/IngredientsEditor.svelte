<script lang="ts">
	import {
		searchIngredients,
		type CreateRecipeIngredientRequest,
		type IngredientResponse
	} from '#lib/api/client.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { appState } from '#lib/state.svelte.ts';
	import type { Unit } from '#lib/types/base.ts';
	import Input from './Input.svelte';
	import Label from './Label.svelte';
	import SearchableSelect from './SearchableSelect.svelte';

	type Props = {
		value: CreateRecipeIngredientRequest[];
	};

	let { value = $bindable() }: Props = $props();

	let quantity = $state<number>();
	let unit = $state<Unit>();
	let unitSearch = $state('');
	let ingredient = $state<IngredientResponse>();
	let ingredientSearch = $state('');
	let ingredientOptions = $state<IngredientResponse[]>([]);
	let searchTimeout: ReturnType<typeof setTimeout>;

	$effect(() => {
		const query = ingredientSearch.trim();

		clearTimeout(searchTimeout);

		if (query.length < 2) {
			ingredientOptions = [];
			return;
		}

		searchTimeout = setTimeout(async () => {
			try {
				ingredientOptions = await searchIngredients(query, { locale: getLocale() });
			} catch (error) {
				console.error('Failed to search ingredients:', error);
				ingredientOptions = [];
			}
		}, 300);

		return () => clearTimeout(searchTimeout);
	});

	function addIngredient() {
		if (!ingredient || !unit) return;
		const existingIndex = value.findIndex(
			(item) =>
				item.ingredientCode === ingredient?.code &&
				item.unitCode === unit?.code &&
				item.unitSystemCode === unit.unitSystemCode
		);

		if (existingIndex !== -1) {
			value = value.map((item, index) =>
				index === existingIndex
					? {
							...item,
							quantity: (item.quantity ?? 0) + Number(quantity)
						}
					: item
			);
		} else {
			value = [
				...value,
				{
					ingredientCode: ingredient.code,
					localeCode: getLocale(),
					unitCode: unit.code,
					unitSystemCode: unit.unitSystemCode,
					ingredientName: ingredient.name,
					quantity: Number(quantity),
					position: value.length
				}
			];
		}
		quantity = 1;
		unit = undefined;
		unitSearch = '';
		ingredient = undefined;
		ingredientSearch = '';
	}

	function removeIngredient(ingredient: CreateRecipeIngredientRequest) {
		value = value.filter(
			(item) =>
				item.ingredientCode !== ingredient.ingredientCode &&
				item.unitCode !== ingredient.unitCode &&
				item.unitSystemCode !== ingredient.unitSystemCode
		);
	}
</script>

<div>
	<Label for="addIngredientButton" required={true}>{m.selectIngredients()}</Label>
	<div>
		{#each value as ingredient (JSON.stringify( [ingredient.ingredientCode, ingredient.unitCode, ingredient.unitSystemCode] ))}
			<div class="flex min-h-13 items-center gap-3 border-orange/15">
				<div class="min-w-0 flex-1 text-sm text-orange">
					<span>
						{ingredient.quantity}{appState.units.find(
							(unit) =>
								unit.code === ingredient.unitCode &&
								unit.unitSystemCode === ingredient.unitSystemCode
						)?.symbol}
					</span>
					<span>
						{ingredient.ingredientName}
					</span>
				</div>

				<button
					type="button"
					onclick={() => removeIngredient(ingredient)}
					aria-label="Remove ingredient"
					class="rounded-full px-2 py-1 text-lg text-orange/50 transition hover:bg-orange/10 hover:text-orange"
				>
					×
				</button>
			</div>
		{/each}
	</div>
	<div class="flex flex-row items-center gap-2">
		<div class="w-26">
			<Input bind:value={quantity} type="number" min="0" step="any" placeholder="Qty" />
		</div>
		<div class="w-26">
			<SearchableSelect
				bind:value={unit}
				bind:search={unitSearch}
				placeholder="Unit"
				options={appState.units}
				getLabel={(unit) => unit?.code.toString() ?? ''}
			/>
		</div>
		<div class="flex-1">
			<SearchableSelect
				bind:value={ingredient}
				bind:search={ingredientSearch}
				placeholder="Ingredient"
				options={ingredientOptions}
				getLabel={(ingredient) => ingredient.name}
			/>
		</div>

		<button
			onclick={(event) => {
				event.preventDefault();
				addIngredient();
			}}
			type="submit"
			id="addIngredientButton"
			disabled={!ingredient || !unit || !quantity}
			aria-label="Add ingredient"
			class="flex size-10 shrink-0 items-center justify-center rounded-full bg-orange text-xl font-semibold text-off-white transition hover:bg-off-white hover:text-orange hover:inset-ring hover:inset-ring-orange disabled:cursor-not-allowed disabled:opacity-40"
		>
			+
		</button>
	</div>
</div>
