<script lang="ts">
	import { onMount } from "svelte";
	import GripIcon from "@lucide/svelte/icons/grip";
	import Move3dIcon from "@lucide/svelte/icons/move-3d";
	import SquarePenIcon from "@lucide/svelte/icons/square-pen";
	import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
	import { Button } from "$lib/components/ui/button/index.js";
	import { ensureValidSession } from "$lib/auth/session";
	import {
		DEFAULT_APPEARANCE,
		loadMode,
		loadOverlayOpacity,
		loadTheme,
		type Mode,
		type Theme,
	} from "$lib/settings/appearance";
	import {
		listMonitors,
		loadOverlayMonitor,
		type MonitorInfo,
	} from "$lib/settings/monitors";
	import {
		loadDictationShortcut,
		loadNewChatShortcut,
		loadOverlayInteractiveShortcut,
		loadOverlayVisibilityShortcut,
	} from "$lib/settings/shortcuts";
	import {
		DEFAULT_SYSTEM,
		applyAlwaysOnTop,
		loadAlwaysOnTop,
		loadAppliedHardwareAcceleration,
		loadAutoLaunch,
		loadHardwareAcceleration,
		loadLaunchHidden,
		loadSoundEffects,
	} from "$lib/settings/system";
	import ChatInput from "./chat/chat-input.svelte";
	import ChatMessages, { type ChatMessage } from "./chat/chat-messages.svelte";
	import {
		enableOverlayFocus,
		isEditableElement,
		releaseOverlayFocus,
	} from "./focus";
	import SessionMenu from "./session-menu.svelte";
	import SettingsDialog from "./settings/settings-dialog.svelte";
	import GameStatus from "./game-status.svelte";

	let ready = $state(false);
	let error = $state<string | null>(null);
	let messages = $state<ChatMessage[]>([]);
	let soundEffects = $state(DEFAULT_SYSTEM.soundEffects);
	let autoLaunch = $state(DEFAULT_SYSTEM.autoLaunch);
	let alwaysOnTop = $state(DEFAULT_SYSTEM.alwaysOnTop);
	let launchHidden = $state(DEFAULT_SYSTEM.launchHidden);
	let hardwareAcceleration = $state(DEFAULT_SYSTEM.hardwareAcceleration);
	/** Value applied to WebView2 this process — restart needed when the toggle differs. */
	let appliedHardwareAcceleration = $state(DEFAULT_SYSTEM.hardwareAcceleration);
	let overlayVisibilityShortcut = $state("");
	let overlayInteractiveShortcut = $state("");
	let dictationShortcut = $state("");
	let newChatShortcut = $state("");
	let mode = $state<Mode>(DEFAULT_APPEARANCE.mode);
	let theme = $state<Theme>(DEFAULT_APPEARANCE.theme);
	let overlayOpacity = $state(DEFAULT_APPEARANCE.overlayOpacity);
	let monitors = $state<MonitorInfo[]>([]);
	let overlayMonitor = $state("");
	let replyGeneration = 0;
	let chatInput = $state<{ toggleDictationFromShortcut: () => void } | null>(
		null,
	);

	onMount(() => {
		let cancelled = false;
		const unlisteners: Array<() => void> = [];

		void (async () => {
			const [
				session,
				loadedSoundEffects,
				loadedAutoLaunch,
				loadedAlwaysOnTop,
				loadedLaunchHidden,
				loadedHardwareAcceleration,
				loadedAppliedHardwareAcceleration,
				loadedVisibilityShortcut,
				loadedInteractiveShortcut,
				loadedDictationShortcut,
				loadedNewChatShortcut,
				loadedMode,
				loadedTheme,
				loadedOverlayOpacity,
				listedMonitors,
				selectedMonitor,
			] = await Promise.all([
				ensureValidSession(),
				loadSoundEffects(),
				loadAutoLaunch(),
				loadAlwaysOnTop(),
				loadLaunchHidden(),
				loadHardwareAcceleration(),
				loadAppliedHardwareAcceleration(),
				loadOverlayVisibilityShortcut(),
				loadOverlayInteractiveShortcut(),
				loadDictationShortcut(),
				loadNewChatShortcut(),
				loadMode(),
				loadTheme(),
				loadOverlayOpacity(),
				listMonitors().catch(() => [] as MonitorInfo[]),
				loadOverlayMonitor().catch(() => null),
			]);
			if (cancelled) return;

			soundEffects = loadedSoundEffects;
			autoLaunch = loadedAutoLaunch;
			alwaysOnTop = loadedAlwaysOnTop;
			launchHidden = loadedLaunchHidden;
			hardwareAcceleration = loadedHardwareAcceleration;
			appliedHardwareAcceleration = loadedAppliedHardwareAcceleration;
			overlayVisibilityShortcut = loadedVisibilityShortcut;
			overlayInteractiveShortcut = loadedInteractiveShortcut;
			dictationShortcut = loadedDictationShortcut;
			newChatShortcut = loadedNewChatShortcut;
			mode = loadedMode;
			theme = loadedTheme;
			overlayOpacity = loadedOverlayOpacity;
			monitors = listedMonitors;
			overlayMonitor = selectedMonitor ?? "";
			// Keep window flag in sync even if the overlay was created earlier
			// with a stale always-on-top value.
			try {
				await applyAlwaysOnTop(loadedAlwaysOnTop);
			} catch {
				// Window API may be unavailable during teardown; UI still shows loaded value.
			}
			if (session) ready = true;
		})();

		void (async () => {
			const webview = getCurrentWebviewWindow();
			const dictationUnlisten = await webview.listen(
				"shortcut-dictation",
				() => {
					chatInput?.toggleDictationFromShortcut();
				},
			);
			const newChatUnlisten = await webview.listen("shortcut-new-chat", () => {
				handleNewChat();
			});
			if (cancelled) {
				dictationUnlisten();
				newChatUnlisten();
				return;
			}
			unlisteners.push(dictationUnlisten, newChatUnlisten);
		})();

		// Listen on the document root so portaled UI (settings dialog, menus)
		// does not look like a leave — only leaving the window releases focus.
		const root = document.documentElement;

		const handleMouseLeave = () => {
			if (isEditableElement(document.activeElement)) return;
			void releaseOverlayFocus();
		};

		const handleMouseEnter = () => {
			void enableOverlayFocus();
		};

		const handleKeyDown = (event: KeyboardEvent) => {
			if (event.key !== "Escape") return;
			if (!isEditableElement(document.activeElement)) return;

			event.preventDefault();
			// releaseOverlayFocus blurs the active element itself.
			void releaseOverlayFocus();
		};

		root.addEventListener("mouseleave", handleMouseLeave);
		root.addEventListener("mouseenter", handleMouseEnter);
		window.addEventListener("keydown", handleKeyDown);

		return () => {
			cancelled = true;
			for (const unlisten of unlisteners) unlisten();
			root.removeEventListener("mouseleave", handleMouseLeave);
			root.removeEventListener("mouseenter", handleMouseEnter);
			window.removeEventListener("keydown", handleKeyDown);
		};
	});

	function handleNewChat() {
		replyGeneration += 1;
		messages = [];
		error = null;
	}

	function handleSend(content: string) {
		messages.push({
			id: crypto.randomUUID(),
			role: "user",
			content,
		});

		const generation = replyGeneration;
		setTimeout(() => {
			if (generation !== replyGeneration) return;

			messages.push({
				id: crypto.randomUUID(),
				role: "assistant",
				content: "Got it — I'll help with that once the coach is wired up.",
			});

			if (soundEffects) {
				const audio = new Audio("/success-chime.mp3");
				void audio.play().catch(() => {});
			}
		}, 3000);
	}
</script>

{#if ready}
	<main
		class="overlay-panel m-0 flex h-full flex-col overflow-hidden overscroll-none rounded-lg text-sm text-foreground"
	>
		<header class="flex shrink-0 items-center justify-between gap-2 px-3 py-2">
			<div class="flex min-w-0 items-center gap-2">
				<img src="/favicon.png" alt="Playbook" class="size-5 shrink-0" />
				<GameStatus />
			</div>
			<div class="flex shrink-0 items-center gap-1">
				<Button
					type="button"
					variant="ghost"
					size="icon-sm"
					class="rounded-md"
					aria-label="New chat"
					disabled={messages.length === 0}
					onclick={handleNewChat}
				>
					<SquarePenIcon />
				</Button>
				<SettingsDialog
					bind:soundEffects
					bind:autoLaunch
					bind:alwaysOnTop
					bind:launchHidden
					bind:hardwareAcceleration
					{appliedHardwareAcceleration}
					bind:overlayVisibilityShortcut
					bind:overlayInteractiveShortcut
					bind:dictationShortcut
					bind:newChatShortcut
					bind:mode
					bind:theme
					bind:overlayOpacity
					bind:monitors
					bind:overlayMonitor
				/>
				<SessionMenu onerror={(message) => (error = message)} />
				<div
					data-tauri-drag-region
					class="flex items-center rounded p-1 text-muted-foreground/60"
					aria-label="Drag to move window"
				>
					<GripIcon class="pointer-events-none size-4" aria-hidden="true" />
				</div>
			</div>
		</header>

		<section
			class="flex min-h-0 flex-1 flex-col overflow-y-auto chat-scrollbar px-3 pb-2"
			aria-label="Chat messages"
		>
			{#if error}
				<p class="text-destructive">{error}</p>
			{/if}
			<ChatMessages {messages} />
		</section>

		<div class="shrink-0 px-3 pt-1">
			<ChatInput
				bind:this={chatInput}
				hasMessages={messages.length > 0}
				onsend={handleSend}
			/>
		</div>
		<footer class="flex items-center justify-end pb-1.5 px-1.5">
			<Move3dIcon
				class="size-3 -rotate-90 text-muted-foreground/60"
				aria-hidden="true"
			/>
			<span class="sr-only">Window can be resized</span>
		</footer>
	</main>
{/if}
