<script lang="ts">
	import { onMount } from "svelte";
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import {
		DEFAULT_SETTINGS,
		OVERLAY_OPACITY_MAX,
		OVERLAY_OPACITY_MIN,
		applyMode,
		applyOverlayOpacity,
		loadMode,
		loadOverlayOpacity,
		saveMode,
		saveOverlayOpacity,
		type Mode,
	} from "$lib/settings/store";

	let opacity = $state(DEFAULT_SETTINGS.overlayOpacity);
	let mode = $state<Mode>(DEFAULT_SETTINGS.mode);
	let modePending = $state(false);

	onMount(() => {
		void (async () => {
			const [loadedMode, loadedOpacity] = await Promise.all([
				loadMode(),
				loadOverlayOpacity(),
			]);
			mode = loadedMode;
			opacity = loadedOpacity;
			applyMode(mode);
			applyOverlayOpacity(opacity);
		})();
	});

	async function handleModeChange(value: string | undefined) {
		if (value !== "light" && value !== "dark") return;
		if (modePending || value === mode) return;

		const previous = mode;
		mode = value;
		applyMode(value);
		modePending = true;
		try {
			await saveMode(value);
		} catch {
			mode = previous;
			applyMode(previous);
		} finally {
			modePending = false;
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
		<Field.Label>Mode</Field.Label>
		<ToggleGroup.Root
			type="single"
			variant="outline"
			size="sm"
			value={mode}
			onValueChange={handleModeChange}
		>
			<ToggleGroup.Item value="light">Light</ToggleGroup.Item>
			<ToggleGroup.Item value="dark">Dark</ToggleGroup.Item>
		</ToggleGroup.Root>
	</Field.Field>
</Field.Group>
