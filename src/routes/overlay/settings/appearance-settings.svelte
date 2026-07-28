<script lang="ts">
	import { onMount } from "svelte";
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import {
		DEFAULT_SETTINGS,
		OVERLAY_OPACITY_MAX,
		OVERLAY_OPACITY_MIN,
		applyOverlayOpacity,
		applyTheme,
		loadOverlayOpacity,
		loadTheme,
		saveOverlayOpacity,
		saveTheme,
		type Theme,
	} from "$lib/settings/store";

	let opacity = $state(DEFAULT_SETTINGS.overlayOpacity);
	let theme = $state<Theme>(DEFAULT_SETTINGS.theme);
	let themePending = $state(false);

	onMount(() => {
		void (async () => {
			const [loadedTheme, loadedOpacity] = await Promise.all([
				loadTheme(),
				loadOverlayOpacity(),
			]);
			theme = loadedTheme;
			opacity = loadedOpacity;
			applyTheme(theme);
			applyOverlayOpacity(opacity);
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

	function handleOpacityChange(value: number) {
		opacity = value;
		applyOverlayOpacity(value);
		void saveOverlayOpacity(value).catch(() => {
			// Persist failed; keep the live preview the user already sees.
		});
	}
</script>

<Field.Group>
	<Field.Field>
		<Field.Label for="opacity">Overlay opacity</Field.Label>
		<Field.Description>{opacity}%</Field.Description>
		<Slider
			id="opacity"
			type="single"
			value={opacity}
			min={OVERLAY_OPACITY_MIN}
			max={OVERLAY_OPACITY_MAX}
			step={1}
			onValueChange={(value) => {
				if (typeof value === "number") handleOpacityChange(value);
			}}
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
