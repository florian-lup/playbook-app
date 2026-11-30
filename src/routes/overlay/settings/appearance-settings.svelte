<script lang="ts">
	import { onMount } from "svelte";
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import {
		OVERLAY_OPACITY_MAX,
		OVERLAY_OPACITY_MIN,
		THEMES,
		applyMode,
		applyOverlayOpacity,
		applyTheme,
		applyTransparentChatBubbles,
		saveMode,
		saveOverlayOpacity,
		saveTheme,
		saveTransparentChatBubbles,
		type Mode,
		type Theme,
	} from "$lib/settings/appearance";
	import { applyOptimisticToggle } from "$lib/settings/optimistic-toggle";
	import {
		getAppearanceSnapshot,
		invalidateAppearanceSnapshot,
	} from "$lib/settings/session";

	let ready = $state(false);
	let mode = $state<Mode>("dark");
	let theme = $state<Theme | "">("neutral");
	/** Last theme actually applied. Clicking it again clears the group; this puts it back. */
	let appliedTheme = $state<Theme>("neutral");
	let overlayOpacity = $state(50);
	let transparentChatBubbles = $state(false);
	let modePending = $state(false);
	let themePending = $state(false);
	let bubblesPending = $state(false);
	let opacityError = $state<string | null>(null);

	onMount(() => {
		let cancelled = false;
		void (async () => {
			const snapshot = await getAppearanceSnapshot();
			if (cancelled) return;
			mode = snapshot.mode;
			theme = snapshot.theme;
			appliedTheme = snapshot.theme;
			overlayOpacity = snapshot.overlayOpacity;
			transparentChatBubbles = snapshot.transparentChatBubbles;
			ready = true;
		})();
		return () => {
			cancelled = true;
			// Next visit should reload so in-session edits aren't overwritten by a stale prefetch.
			invalidateAppearanceSnapshot();
		};
	});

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

	function isTheme(value: string | undefined): value is Theme {
		return (
			typeof value === "string" &&
			(THEMES as readonly string[]).includes(value)
		);
	}

	async function handleThemeChange(value: string | undefined) {
		// The group clears itself when the active theme is clicked, and the
		// bind writes that empty value before this runs.
		if (!isTheme(value) || themePending || value === appliedTheme) {
			theme = appliedTheme;
			return;
		}
		const next = value;
		const previous = appliedTheme;
		theme = next;
		appliedTheme = next;
		applyTheme(next);
		themePending = true;
		try {
			await saveTheme(next);
		} catch {
			theme = previous;
			appliedTheme = previous;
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

	function handleTransparentBubblesChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => transparentChatBubbles,
			set: (value) => {
				transparentChatBubbles = value;
				applyTransparentChatBubbles(value);
			},
			isPending: () => bubblesPending,
			setPending: (pending) => {
				bubblesPending = pending;
			},
			save: saveTransparentChatBubbles,
		});
	}
</script>

{#if ready}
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
				<Field.Label for="transparent-chat-bubbles">
					Transparent chat bubbles
				</Field.Label>
				<Field.Description>Use the overlay opacity on message bubbles</Field.Description>
			</Field.Content>
			<Switch
				id="transparent-chat-bubbles"
				checked={transparentChatBubbles}
				onCheckedChange={handleTransparentBubblesChange}
			/>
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
				bind:value={theme}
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
{/if}
