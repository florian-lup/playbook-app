<script lang="ts">
	import { onMount } from "svelte";
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import {
		getShortcutsSnapshot,
		invalidateShortcutsSnapshot,
	} from "$lib/settings/session";
	import {
		formatAcceleratorForDisplay,
		keyboardEventToAccelerator,
		setDictationShortcut,
		setNewChatShortcut,
		setOverlayInteractiveShortcut,
		setOverlayVisibilityShortcut,
	} from "$lib/settings/shortcuts";

	type ShortcutId = "visibility" | "interactive" | "dictation" | "newChat";

	const SHORTCUTS: {
		id: ShortcutId;
		label: string;
		description: string;
		save: (accelerator: string) => Promise<string>;
	}[] = [
		{
			id: "visibility",
			label: "Show / hide overlay",
			description: "Toggle overlay window visibility",
			save: setOverlayVisibilityShortcut,
		},
		{
			id: "interactive",
			label: "Interactive mode",
			description: "Toggle overlay click-through",
			save: setOverlayInteractiveShortcut,
		},
		{
			id: "dictation",
			label: "Dictation",
			description: "Start or stop voice dictation",
			save: setDictationShortcut,
		},
		{
			id: "newChat",
			label: "New chat",
			description: "Clear the current conversation",
			save: setNewChatShortcut,
		},
	];

	let ready = $state(false);
	let overlayVisibilityShortcut = $state("");
	let overlayInteractiveShortcut = $state("");
	let dictationShortcut = $state("");
	let newChatShortcut = $state("");
	let recording = $state<ShortcutId | null>(null);
	let pending = $state(false);
	let error = $state<string | null>(null);

	onMount(() => {
		let cancelled = false;
		void (async () => {
			const snapshot = await getShortcutsSnapshot();
			if (cancelled) return;
			overlayVisibilityShortcut = snapshot.overlayVisibility;
			overlayInteractiveShortcut = snapshot.overlayInteractive;
			dictationShortcut = snapshot.dictation;
			newChatShortcut = snapshot.newChat;
			ready = true;
		})();
		return () => {
			cancelled = true;
			invalidateShortcutsSnapshot();
		};
	});

	function getValue(id: ShortcutId): string {
		switch (id) {
			case "visibility":
				return overlayVisibilityShortcut;
			case "interactive":
				return overlayInteractiveShortcut;
			case "dictation":
				return dictationShortcut;
			case "newChat":
				return newChatShortcut;
		}
	}

	function setValue(id: ShortcutId, value: string) {
		switch (id) {
			case "visibility":
				overlayVisibilityShortcut = value;
				break;
			case "interactive":
				overlayInteractiveShortcut = value;
				break;
			case "dictation":
				dictationShortcut = value;
				break;
			case "newChat":
				newChatShortcut = value;
				break;
		}
	}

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
		const shortcut = SHORTCUTS.find((item) => item.id === id);
		if (!shortcut) return;

		recording = null;
		pending = true;
		error = null;

		const previous = getValue(id);
		setValue(id, accelerator);
		try {
			setValue(id, await shortcut.save(accelerator));
		} catch (e) {
			setValue(id, previous);
			error = e instanceof Error ? e.message : String(e);
		} finally {
			pending = false;
		}
	}

	function displayValue(id: ShortcutId): string {
		if (recording === id) return "Press a shortcut…";
		return formatAcceleratorForDisplay(getValue(id));
	}
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if ready}
	<Field.Group>
		{#each SHORTCUTS as shortcut (shortcut.id)}
			<Field.Field>
				<Field.Content>
					<Field.Label>{shortcut.label}</Field.Label>
					<Field.Description>{shortcut.description}</Field.Description>
				</Field.Content>
				<div class="flex w-full items-center justify-between gap-2">
					<kbd
						class="bg-muted text-muted-foreground inline-flex h-8 items-center rounded-md px-2.5 font-mono text-xs"
					>
						{displayValue(shortcut.id)}
					</kbd>
					<!-- Keep one button in the DOM so dialog focus trap doesn't jump to the top. -->
					<Button
						type="button"
						variant="outline"
						size="sm"
						class="rounded-md"
						disabled={pending}
						onclick={() =>
							recording === shortcut.id
								? cancelRecording()
								: startRecording(shortcut.id)}
					>
						{recording === shortcut.id ? "Cancel" : "Change"}
					</Button>
				</div>
			</Field.Field>
		{/each}
		{#if error}
			<Field.FieldError>{error}</Field.FieldError>
		{/if}
	</Field.Group>
{/if}
