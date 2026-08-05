<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import {
		DEFAULT_APPEARANCE,
		OVERLAY_OPACITY_MAX,
		OVERLAY_OPACITY_MIN,
		THEMES,
		applyMode,
		applyOverlayOpacity,
		applyTheme,
		saveMode,
		saveOverlayOpacity,
		saveTheme,
		type Mode,
		type Theme,
	} from "$lib/settings/appearance";

	let {
		mode = $bindable<Mode>(DEFAULT_APPEARANCE.mode),
		theme = $bindable<Theme>(DEFAULT_APPEARANCE.theme),
		overlayOpacity = $bindable(DEFAULT_APPEARANCE.overlayOpacity),
	}: {
		mode?: Mode;
		theme?: Theme;
		overlayOpacity?: number;
	} = $props();

	let modePending = $state(false);
	let themePending = $state(false);
	let opacityError = $state<string | null>(null);

	async function handleModeChange(checked: boolean) {
		const next: Mode = checked ? "dark" : "light";
		if (modePending || next === mode) return;

		const previous = mode;
		mode = next;
		applyMode(next);
		modePending = true;
		try {
			await saveMode(next);
		} catch {
			mode = previous;
			applyMode(previous);
		} finally {
			modePending = false;
		}
	}

	async function handleThemeChange(value: string | undefined) {
		if (
			!value ||
			!(THEMES as readonly string[]).includes(value) ||
			themePending ||
			value === theme
		) {
			return;
		}
		const next = value as Theme;

		const previous = theme;
		theme = next;
		applyTheme(next);
		themePending = true;
		try {
			await saveTheme(next);
		} catch {
			theme = previous;
			applyTheme(previous);
		} finally {
			themePending = false;
		}
	}

	function handleOpacityChange(value: number) {
		overlayOpacity = value;
		applyOverlayOpacity(value);
		void saveOverlayOpacity(value).then(
			() => {
				opacityError = null;
			},
			() => {
				// Keep the live preview the user already sees, but tell them
				// the value on disk didn't change.
				opacityError = "Couldn't save opacity — it will reset on restart.";
			},
		);
	}
</script>

<Field.Group>
	<Field.Field>
		<Field.Label for="opacity">Overlay opacity</Field.Label>
		<Field.Description>{overlayOpacity}%</Field.Description>
		<Slider
			id="opacity"
			type="single"
			value={overlayOpacity}
			min={OVERLAY_OPACITY_MIN}
			max={OVERLAY_OPACITY_MAX}
			step={1}
			onValueChange={(value) => {
				if (typeof value === "number") handleOpacityChange(value);
			}}
		/>
		{#if opacityError}
			<Field.FieldError>{opacityError}</Field.FieldError>
		{/if}
	</Field.Field>

	<Field.Field orientation="horizontal">
		<Field.Content>
			<Field.Label for="dark-mode">Mode</Field.Label>
			<Field.Description>Switch between light and dark mode</Field.Description>
		</Field.Content>
		<Switch
			id="dark-mode"
			checked={mode === "dark"}
			disabled={modePending}
			onCheckedChange={handleModeChange}
		/>
	</Field.Field>

	<Field.Field>
		<Field.Label>Themes</Field.Label>
		<ToggleGroup.Root
			type="single"
			variant="outline"
			size="sm"
			value={theme}
			onValueChange={handleThemeChange}
		>
			<ToggleGroup.Item value="neutral">Neutral</ToggleGroup.Item>
			<ToggleGroup.Item value="cyan">Cyan</ToggleGroup.Item>
			<ToggleGroup.Item value="emerald">Emerald</ToggleGroup.Item>
			<ToggleGroup.Item value="amber">Amber</ToggleGroup.Item>
			<ToggleGroup.Item value="rose">Rose</ToggleGroup.Item>
		</ToggleGroup.Root>
	</Field.Field>
</Field.Group>
