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
		resumeShortcuts,
		setNewChatShortcut,
		setOverlayInteractiveShortcut,
		setOverlayVisibilityShortcut,
		suspendShortcuts,
	} from "$lib/settings/shortcuts";

	type ShortcutId = "visibility" | "interactive" | "newChat";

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
			id: "newChat",
			label: "New chat",
			description: "Clear the current conversation",
			save: setNewChatShortcut,
		},
	];

	let ready = $state(false);
	let overlayVisibilityShortcut = $state("");
	let overlayInteractiveShortcut = $state("");
	let newChatShortcut = $state("");
	let recording = $state<ShortcutId | null>(null);
	let pending = $state(false);
	/** Shortcut row that rejected a combo already used by another action. */
	let alreadyUsed = $state<ShortcutId | null>(null);
	let alreadyUsedTimer: ReturnType<typeof setTimeout> | undefined;

	const ALREADY_USED_MS = 3000;

	// Bumped on every start and every disarm, so a start that finishes after
	// the user cancelled does not leave the row in recording mode.
	let request = 0;
	let suspended = false;
	let tail: Promise<void> = Promise.resolve();

	function enqueue(task: () => Promise<void>): Promise<void> {
		const run = tail.then(task, task);
		tail = run.then(
			() => undefined,
			() => undefined,
		);
		return run;
	}

	onMount(() => {
		let cancelled = false;
		void (async () => {
			const snapshot = await getShortcutsSnapshot();
			if (cancelled) return;
			overlayVisibilityShortcut = snapshot.overlayVisibility;
			overlayInteractiveShortcut = snapshot.overlayInteractive;
			newChatShortcut = snapshot.newChat;
			ready = true;
		})();
		return () => {
			cancelled = true;
			invalidateShortcutsSnapshot();
			clearTimeout(alreadyUsedTimer);
			void disarmRecording();
		};
	});

	function clearAlreadyUsed() {
		clearTimeout(alreadyUsedTimer);
		alreadyUsed = null;
	}

	function showAlreadyUsed(id: ShortcutId) {
		alreadyUsed = id;
		clearTimeout(alreadyUsedTimer);
		alreadyUsedTimer = setTimeout(() => {
			alreadyUsed = null;
		}, ALREADY_USED_MS);
	}

	function isAlreadyUsed(e: unknown): boolean {
		const message = e instanceof Error ? e.message : String(e);
		return message.toLowerCase().includes("already used");
	}

	async function startRecording(id: ShortcutId) {
		clearAlreadyUsed();
		const token = ++request;
		try {
			await enqueue(async () => {
				if (token !== request) return;
				if (suspended) return;
				await suspendShortcuts();
				suspended = true;
			});
		} catch (e) {
			if (token !== request) return;
			if (isAlreadyUsed(e)) showAlreadyUsed(id);
			return;
		}
		if (token !== request) return;
		recording = id;
	}

	function cancelRecording() {
		void disarmRecording();
	}

	async function disarmRecording() {
		request += 1;
		recording = null;
		try {
			await enqueue(async () => {
				if (!suspended) return;
				await resumeShortcuts();
				suspended = false;
			});
		} catch {
			// Restoring the hotkeys failed. A conflict on the row stays visible.
		}
	}

	function getValue(id: ShortcutId): string {
		switch (id) {
			case "visibility":
				return overlayVisibilityShortcut;
			case "interactive":
				return overlayInteractiveShortcut;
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
			case "newChat":
				newChatShortcut = value;
				break;
		}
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
		clearAlreadyUsed();

		const previous = getValue(id);
		setValue(id, accelerator);
		try {
			setValue(id, await shortcut.save(accelerator));
		} catch (e) {
			setValue(id, previous);
			if (isAlreadyUsed(e)) showAlreadyUsed(id);
		} finally {
			pending = false;
			await disarmRecording();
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
					<div class="flex min-w-0 items-center gap-2">
						<kbd
							class="bg-muted text-muted-foreground inline-flex h-8 shrink-0 items-center rounded-md px-2.5 font-mono text-xs"
						>
							{displayValue(shortcut.id)}
						</kbd>
						{#if alreadyUsed === shortcut.id}
							<span class="text-destructive text-xs" role="alert">Already used</span>
						{/if}
					</div>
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
	</Field.Group>
{/if}
