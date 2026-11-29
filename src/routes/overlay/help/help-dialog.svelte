<script lang="ts">
	import { onMount } from "svelte";
	import CircleHelpIcon from "@lucide/svelte/icons/circle-help";
	import { buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Tooltip from "$lib/components/ui/tooltip/index.js";
	import * as Dialog from "$lib/components/ui/dialog/index.js";
	import {
		loadOnboardingCompleted,
		markOnboardingCompleted,
	} from "$lib/settings/onboarding";
	import {
		DEFAULT_SHORTCUTS,
		formatAcceleratorForDisplay,
		loadNewChatShortcut,
		loadOverlayInteractiveShortcut,
		loadOverlayVisibilityShortcut,
	} from "$lib/settings/shortcuts";
	import { cn } from "$lib/utils.js";

	let open = $state(false);
	let showHide = $state<string>(DEFAULT_SHORTCUTS.overlayVisibility);
	let interactive = $state<string>(DEFAULT_SHORTCUTS.overlayInteractive);
	let newChat = $state<string>(DEFAULT_SHORTCUTS.newChat);

	const tips = $derived([
		{
			title: "Show / hide",
			body: `Press ${formatAcceleratorForDisplay(showHide)} to toggle the overlay.`,
		},
		{
			title: "Interactive mode",
			body: `Press ${formatAcceleratorForDisplay(interactive)} to click the overlay. When off, clicks pass through to your game.`,
		},
		{
			title: "Chat",
			body: `Ask questions in the input below. ${formatAcceleratorForDisplay(newChat)} starts a new chat.`,
		},
		{
			title: "Move & settings",
			body: "Drag the grip in the header to move the window. Open Settings to change appearance, system options, and shortcuts.",
		},
	]);

	let shortcutLoad = 0;

	async function loadShortcuts() {
		const load = ++shortcutLoad;
		const [visibility, interactiveShortcut, newChatShortcut] = await Promise.all([
			loadOverlayVisibilityShortcut(),
			loadOverlayInteractiveShortcut(),
			loadNewChatShortcut(),
		]);
		if (load !== shortcutLoad) return;
		showHide = visibility;
		interactive = interactiveShortcut;
		newChat = newChatShortcut;
	}

	onMount(() => {
		let cancelled = false;
		void loadShortcuts();
		void (async () => {
			const completed = await loadOnboardingCompleted();
			if (cancelled || completed) return;
			open = true;
		})();
		return () => {
			cancelled = true;
			shortcutLoad += 1;
		};
	});

	function handleOpenChange(isOpen: boolean) {
		if (isOpen) {
			void loadShortcuts();
			return;
		}
		void markOnboardingCompleted();
	}
</script>

<Dialog.Root bind:open onOpenChange={handleOpenChange}>
	<Tooltip.Root>
		<Tooltip.Trigger>
			{#snippet child({ props })}
				<Dialog.Trigger
					{...props}
					type="button"
					class={cn(
						buttonVariants({ variant: "ghost", size: "icon-sm" }),
						"rounded-md",
					)}
					aria-label="Help"
				>
					<CircleHelpIcon />
				</Dialog.Trigger>
			{/snippet}
		</Tooltip.Trigger>
		<Tooltip.Content side="bottom">
			<p>Help</p>
		</Tooltip.Content>
	</Tooltip.Root>
	<Dialog.Content
		class="max-h-[calc(100%-2rem)] overflow-y-auto rounded-lg shadow-none ring-0 chat-scrollbar"
	>
		<Dialog.Header>
			<Dialog.Title>How to use Playbook</Dialog.Title>
			<Dialog.Description>
				A quick overview of the overlay. Shortcuts can be changed in
				Settings.
			</Dialog.Description>
		</Dialog.Header>

		<ul class="flex flex-col gap-3">
			{#each tips as tip (tip.title)}
				<li class="flex flex-col gap-0.5">
					<span class="text-sm font-medium">{tip.title}</span>
					<span class="text-muted-foreground text-xs leading-relaxed">
						{tip.body}
					</span>
				</li>
			{/each}
		</ul>
	</Dialog.Content>
</Dialog.Root>
