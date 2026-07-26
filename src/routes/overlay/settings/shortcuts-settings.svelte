<script lang="ts">
	import { onMount } from "svelte";
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import {
		DEFAULT_SETTINGS,
		keyboardEventToAccelerator,
		loadOverlayVisibilityShortcut,
		setOverlayVisibilityShortcut,
	} from "$lib/settings/store";

	let overlayVisibilityShortcut = $state(
		DEFAULT_SETTINGS.shortcuts.overlayVisibility,
	);
	let recording = $state(false);
	let pending = $state(false);
	let error = $state<string | null>(null);

	onMount(() => {
		void loadOverlayVisibilityShortcut()
			.then((value) => {
				overlayVisibilityShortcut = value;
			})
			.catch(() => {
				overlayVisibilityShortcut =
					DEFAULT_SETTINGS.shortcuts.overlayVisibility;
			});
	});

	function startRecording() {
		error = null;
		recording = true;
	}

	function cancelRecording() {
		recording = false;
	}

	async function handleKeyDown(event: KeyboardEvent) {
		if (!recording || pending) return;

		event.preventDefault();
		event.stopPropagation();

		if (event.key === "Escape") {
			cancelRecording();
			return;
		}

		const accelerator = keyboardEventToAccelerator(event);
		if (!accelerator) return;

		recording = false;
		pending = true;
		error = null;
		const previous = overlayVisibilityShortcut;
		overlayVisibilityShortcut = accelerator;

		try {
			overlayVisibilityShortcut =
				await setOverlayVisibilityShortcut(accelerator);
		} catch (e) {
			overlayVisibilityShortcut = previous;
			error = e instanceof Error ? e.message : String(e);
		} finally {
			pending = false;
		}
	}
</script>

<svelte:window onkeydown={handleKeyDown} />

<Field.Group>
	<Field.Field>
		<Field.Content>
			<Field.Label>Show / hide overlay</Field.Label>
			<Field.Description>
				Shortcut to toggle the overlay window visibility
			</Field.Description>
		</Field.Content>
		<div class="flex w-full items-center justify-between gap-2">
			<kbd
				class="bg-muted text-muted-foreground inline-flex h-8 items-center rounded-md px-2.5 font-mono text-xs"
			>
				{recording ? "Press a shortcut…" : overlayVisibilityShortcut}
			</kbd>
			{#if recording}
				<Button
					type="button"
					variant="outline"
					size="sm"
					class="rounded-md"
					disabled={pending}
					onclick={cancelRecording}
				>
					Cancel
				</Button>
			{:else}
				<Button
					type="button"
					variant="outline"
					size="sm"
					class="rounded-md"
					disabled={pending}
					onclick={startRecording}
				>
					Change
				</Button>
			{/if}
		</div>
		{#if error}
			<Field.FieldError>{error}</Field.FieldError>
		{/if}
	</Field.Field>
</Field.Group>
