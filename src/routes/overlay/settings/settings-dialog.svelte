<script lang="ts">
	import ArrowLeftIcon from "@lucide/svelte/icons/arrow-left";
	import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
	import KeyboardIcon from "@lucide/svelte/icons/keyboard";
	import MonitorIcon from "@lucide/svelte/icons/monitor";
	import PaletteIcon from "@lucide/svelte/icons/palette";
	import SettingsIcon from "@lucide/svelte/icons/settings";
	import type { Component } from "svelte";
	import { Button, buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Dialog from "$lib/components/ui/dialog/index.js";
	import {
		DEFAULT_APPEARANCE,
		type Mode,
		type Theme,
	} from "$lib/settings/appearance";
	import {
		listMonitors,
		loadOverlayMonitor,
		type MonitorInfo,
	} from "$lib/settings/monitors";
	import { DEFAULT_SYSTEM } from "$lib/settings/system";
	import { cn } from "$lib/utils.js";
	import AppearanceSettings from "./appearance-settings.svelte";
	import ShortcutsSettings from "./shortcuts-settings.svelte";
	import SystemSettings from "./system-settings.svelte";

	type SettingsSection = "appearance" | "system" | "shortcuts";

	const sections: {
		id: SettingsSection;
		label: string;
		description: string;
		icon: Component;
	}[] = [
		{
			id: "appearance",
			label: "Appearance",
			description: "Themes, mode, and opacity",
			icon: PaletteIcon,
		},
		{
			id: "system",
			label: "System",
			description: "Display, startup, and sound",
			icon: MonitorIcon,
		},
		{
			id: "shortcuts",
			label: "Shortcuts",
			description: "Keyboard shortcuts",
			icon: KeyboardIcon,
		},
	];

	let {
		soundEffects = $bindable(DEFAULT_SYSTEM.soundEffects),
		autoLaunch = $bindable(DEFAULT_SYSTEM.autoLaunch),
		alwaysOnTop = $bindable(DEFAULT_SYSTEM.alwaysOnTop),
		launchHidden = $bindable(DEFAULT_SYSTEM.launchHidden),
		hardwareAcceleration = $bindable(DEFAULT_SYSTEM.hardwareAcceleration),
		appliedHardwareAcceleration = DEFAULT_SYSTEM.hardwareAcceleration,
		overlayVisibilityShortcut = $bindable(""),
		overlayInteractiveShortcut = $bindable(""),
		dictationShortcut = $bindable(""),
		newChatShortcut = $bindable(""),
		mode = $bindable<Mode>(DEFAULT_APPEARANCE.mode),
		theme = $bindable<Theme>(DEFAULT_APPEARANCE.theme),
		overlayOpacity = $bindable(DEFAULT_APPEARANCE.overlayOpacity),
		monitors = $bindable([]),
		overlayMonitor = $bindable(""),
	}: {
		soundEffects?: boolean;
		autoLaunch?: boolean;
		alwaysOnTop?: boolean;
		launchHidden?: boolean;
		hardwareAcceleration?: boolean;
		appliedHardwareAcceleration?: boolean;
		overlayVisibilityShortcut?: string;
		overlayInteractiveShortcut?: string;
		dictationShortcut?: string;
		newChatShortcut?: string;
		mode?: Mode;
		theme?: Theme;
		overlayOpacity?: number;
		monitors?: MonitorInfo[];
		overlayMonitor?: string;
	} = $props();

	let open = $state(false);
	let activeSection = $state<SettingsSection | null>(null);

	const activeSectionMeta = $derived(
		sections.find((section) => section.id === activeSection) ?? null,
	);

	function handleOpenChange(isOpen: boolean) {
		// Reset on open so the close animation keeps the current section visible.
		if (isOpen) {
			activeSection = null;
			void refreshDisplaySettings();
		}
	}

	/**
	 * Rust rewrites `overlayMonitor` when the window is dragged to another
	 * monitor, so re-fetch on open instead of trusting the mount-time value.
	 */
	async function refreshDisplaySettings() {
		const [listed, selected] = await Promise.all([
			listMonitors().catch(() => null),
			loadOverlayMonitor().then(
				(value) => value ?? "",
				() => null,
			),
		]);
		if (listed !== null) monitors = listed;
		if (selected !== null) overlayMonitor = selected;
	}
</script>

<Dialog.Root bind:open onOpenChange={handleOpenChange}>
	<Dialog.Trigger
		type="button"
		class={cn(
			buttonVariants({ variant: "ghost", size: "icon-sm" }),
			"rounded-md",
		)}
		aria-label="Settings"
	>
		<SettingsIcon />
	</Dialog.Trigger>
	<Dialog.Content
		class="max-h-[calc(100%-2rem)] overflow-y-auto rounded-lg shadow-none ring-0 chat-scrollbar"
	>
		{#if activeSection === null}
			<Dialog.Header>
				<Dialog.Title>Settings</Dialog.Title>
				<Dialog.Description
					>Manage your Playbook preferences.</Dialog.Description
				>
			</Dialog.Header>

			<nav class="flex flex-col gap-1" aria-label="Settings categories">
				{#each sections as section (section.id)}
					{@const Icon = section.icon}
					<Button
						type="button"
						variant="ghost"
						class="h-auto w-full justify-start gap-3 rounded-md px-3 py-2.5"
						onclick={() => (activeSection = section.id)}
					>
						<Icon class="text-muted-foreground size-4 shrink-0" />
						<span class="flex min-w-0 flex-1 flex-col items-start gap-0.5">
							<span class="text-sm font-medium">{section.label}</span>
							<span class="text-muted-foreground text-xs font-normal">
								{section.description}
							</span>
						</span>
						<ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
					</Button>
				{/each}
			</nav>
		{:else if activeSectionMeta}
			<Dialog.Header>
				<div class="flex items-center gap-1">
					<Button
						type="button"
						variant="ghost"
						size="icon-sm"
						class="rounded-md"
						aria-label="Back to settings"
						onclick={() => (activeSection = null)}
					>
						<ArrowLeftIcon />
					</Button>
					<Dialog.Title>{activeSectionMeta.label}</Dialog.Title>
				</div>
				<Dialog.Description class="sr-only">
					{activeSectionMeta.description}
				</Dialog.Description>
			</Dialog.Header>

			{#if activeSection === "appearance"}
				<AppearanceSettings bind:mode bind:theme bind:overlayOpacity />
			{:else if activeSection === "system"}
				<SystemSettings
					bind:soundEffects
					bind:alwaysOnTop
					bind:launchHidden
					bind:hardwareAcceleration
					{appliedHardwareAcceleration}
					bind:autoLaunch
					{monitors}
					bind:overlayMonitor
				/>
			{:else if activeSection === "shortcuts"}
				<ShortcutsSettings
					bind:overlayVisibilityShortcut
					bind:overlayInteractiveShortcut
					bind:dictationShortcut
					bind:newChatShortcut
				/>
			{/if}
		{/if}
	</Dialog.Content>
</Dialog.Root>
