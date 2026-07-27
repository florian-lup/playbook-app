<script lang="ts">
	import { onMount } from "svelte";
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import {
		keyboardEventToAccelerator,
		loadOverlayInteractiveShortcut,
		loadOverlayVisibilityShortcut,
		setOverlayInteractiveShortcut,
		setOverlayVisibilityShortcut,
	} from "$lib/settings/store";

	type ShortcutId = "visibility" | "interactive";

	let overlayVisibilityShortcut = $state("");
	let overlayInteractiveShortcut = $state("");
	let recording = $state<ShortcutId | null>(null);
	let pending = $state(false);
	let error = $state<string | null>(null);

	onMount(() => {
		void Promise.all([
			loadOverlayVisibilityShortcut(),
			loadOverlayInteractiveShortcut(),
		]).then(([visibility, interactive]) => {
			overlayVisibilityShortcut = visibility;
			overlayInteractiveShortcut = interactive;
		});
	});

	function startRecording(id: ShortcutId) {
		error = null;
		recording = id;
	}

	function cancelRecording() {
		recording = null;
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

		const id = recording;
		recording = null;
		pending = true;
		error = null;

		if (id === "visibility") {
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
			return;
		}

		const previous = overlayInteractiveShortcut;
		overlayInteractiveShortcut = accelerator;
		try {
			overlayInteractiveShortcut =
				await setOverlayInteractiveShortcut(accelerator);
		} catch (e) {
			overlayInteractiveShortcut = previous;
			error = e instanceof Error ? e.message : String(e);
		} finally {
			pending = false;
		}
	}

	function displayValue(id: ShortcutId): string {
		if (recording === id) return "Press a shortcut…";
		return id === "visibility"
			? overlayVisibilityShortcut
			: overlayInteractiveShortcut;
	}
</script>

<svelte:window onkeydown={handleKeyDown} />

<Field.Group>
	<Field.Field>
		<Field.Content>
			<Field.Label>Show / hide overlay</Field.Label>
			<Field.Description>
				Shortcut to toggle overlay window visibility
			</Field.Description>
		</Field.Content>
		<div class="flex w-full items-center justify-between gap-2">
			<kbd
				class="bg-muted text-muted-foreground inline-flex h-8 items-center rounded-md px-2.5 font-mono text-xs"
			>
				{displayValue("visibility")}
			</kbd>
			{#if recording === "visibility"}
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
					onclick={() => startRecording("visibility")}
				>
					Change
				</Button>
			{/if}
		</div>
	</Field.Field>

	<Field.Field>
		<Field.Content>
			<Field.Label>Interactive mode</Field.Label>
			<Field.Description>
				Shortcut to toggle overlay click-through
			</Field.Description>
		</Field.Content>
		<div class="flex w-full items-center justify-between gap-2">
			<kbd
				class="bg-muted text-muted-foreground inline-flex h-8 items-center rounded-md px-2.5 font-mono text-xs"
			>
				{displayValue("interactive")}
			</kbd>
			{#if recording === "interactive"}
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
					onclick={() => startRecording("interactive")}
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
