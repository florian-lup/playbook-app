<script lang="ts">
	import { onMount } from "svelte";
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import {
		DEFAULT_SETTINGS,
		applyTheme,
		loadTheme,
		saveTheme,
		type Theme,
	} from "$lib/settings/store";

	let opacity = $state(70);
	let theme = $state<Theme>(DEFAULT_SETTINGS.theme);
	let themePending = $state(false);

	onMount(() => {
		void (async () => {
			theme = await loadTheme();
			applyTheme(theme);
		})();
	});

	async function handleThemeChange(value: string | undefined) {
		if (value !== "light" && value !== "dark") return;
		if (themePending || value === theme) return;

		const previous = theme;
		theme = value;
		applyTheme(value);
		themePending = true;
		try {
			await saveTheme(value);
		} catch {
			theme = previous;
			applyTheme(previous);
		} finally {
			themePending = false;
		}
	}
</script>

<Field.Group>
	<Field.Field>
		<Field.Label for="opacity">Overlay opacity</Field.Label>
		<Field.Description>{opacity}%</Field.Description>
		<Slider
			id="opacity"
			type="single"
			bind:value={opacity}
			min={20}
			max={100}
			step={1}
		/>
	</Field.Field>

	<Field.Field>
		<Field.Label>Theme</Field.Label>
		<ToggleGroup.Root
			type="single"
			variant="outline"
			size="sm"
			value={theme}
			onValueChange={handleThemeChange}
		>
			<ToggleGroup.Item value="light">Light</ToggleGroup.Item>
			<ToggleGroup.Item value="dark">Dark</ToggleGroup.Item>
		</ToggleGroup.Root>
	</Field.Field>
</Field.Group>
