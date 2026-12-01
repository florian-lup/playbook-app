<script lang="ts">
	import { onMount } from "svelte";
	import GripIcon from "@lucide/svelte/icons/grip";
	import Move3dIcon from "@lucide/svelte/icons/move-3d";
	import SquarePenIcon from "@lucide/svelte/icons/square-pen";
	import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
	import { exit } from "@tauri-apps/plugin-process";
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Tooltip from "$lib/components/ui/tooltip/index.js";
	import { ensureSignedIn } from "$lib/auth/session";
	import { loadSoundEffects } from "$lib/settings/system";
	import { Chat } from "./chat/chat.svelte";
	import ChatHistory from "./chat/chat-history.svelte";
	import ChatInput from "./chat/chat-input.svelte";
	import ChatMessages from "./chat/chat-messages.svelte";
	import {
		enableOverlayFocus,
		isEditableElement,
		releaseOverlayFocus,
	} from "./focus";
	import HelpDialog from "./help/help-dialog.svelte";
	import SessionMenu from "./session-menu.svelte";
	import SettingsDialog from "./settings/settings-dialog.svelte";
	import GameStatus from "./game-status.svelte";

	const chat = new Chat();

	let ready = $state(false);

	onMount(() => {
		let cancelled = false;
		const unlisteners: Array<() => void> = [];

		void (async () => {
			const [signedIn] = await Promise.all([
				ensureSignedIn(),
				// Populate the sound-effects cache for chat cues.
				loadSoundEffects(),
			]);
			if (cancelled) return;
			if (signedIn) ready = true;
		})();

		void (async () => {
			const webview = getCurrentWebviewWindow();
			const listeners = await Promise.all([
				webview.listen("shortcut-new-chat", () => {
					chat.newChat();
				}),
				// Tray "Quit": finish saving chat, then exit. Rust exits on its
				// own after a short grace period if this never answers.
				webview.listen("quit-requested", () => {
					void chat.flush().finally(() => exit(0));
				}),
			]);
			if (cancelled) {
				for (const unlisten of listeners) unlisten();
				return;
			}
			unlisteners.push(...listeners);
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
</script>

{#if ready}
	<main
		class="overlay-panel m-0 flex h-full flex-col overflow-hidden overscroll-none rounded-lg text-sm text-foreground"
	>
		<Tooltip.Provider>
			<header class="flex shrink-0 items-center justify-between gap-2 px-3 py-2">
				<div class="flex min-w-0 items-center gap-2">
					<img src="/favicon.png" alt="Playbook" class="size-5 shrink-0" />
					<GameStatus />
				</div>
				<div class="flex shrink-0 items-center gap-1">
					<Tooltip.Root>
						<Tooltip.Trigger>
							{#snippet child({ props })}
								<!-- Disabled buttons ignore hover, so the span keeps the tooltip. -->
								{@const { tabindex: _tabindex, ...triggerProps } = props}
								<span {...triggerProps} class="inline-flex">
									<Button
										type="button"
										variant="ghost"
										size="icon-sm"
										class="rounded-md"
										aria-label="New chat"
										disabled={chat.isBlank}
										onclick={() => chat.newChat()}
									>
										<SquarePenIcon />
									</Button>
								</span>
							{/snippet}
						</Tooltip.Trigger>
						<Tooltip.Content side="bottom">
							<p>New chat</p>
						</Tooltip.Content>
					</Tooltip.Root>
					<ChatHistory
						conversations={chat.conversations}
						activeId={chat.conversationId}
						loading={chat.historyLoading}
						loadingMore={chat.historyLoadingMore}
						hasMore={chat.hasMoreHistory}
						loaded={chat.historyLoaded}
						error={chat.historyError}
						onselect={chat.open}
						ondelete={chat.remove}
						onrefresh={chat.refreshHistory}
						onloadmore={chat.loadMoreHistory}
					/>
					<SettingsDialog />
					<HelpDialog />
					<SessionMenu
						onerror={chat.setError}
						onbeforeexit={() => chat.flush()}
					/>
					<Tooltip.Root>
						<Tooltip.Trigger>
							{#snippet child({ props })}
								<div
									{...props}
									data-tauri-drag-region
									class="flex items-center rounded p-1 text-muted-foreground/60"
									aria-label="Drag to move window"
								>
									<GripIcon
										class="pointer-events-none size-4"
										aria-hidden="true"
									/>
								</div>
							{/snippet}
						</Tooltip.Trigger>
						<Tooltip.Content side="bottom">
							<p>Drag to move window</p>
						</Tooltip.Content>
					</Tooltip.Root>
				</div>
			</header>

			<section
				class="flex min-h-0 flex-1 flex-col overflow-y-auto chat-scrollbar px-3 pb-2"
				aria-label="Chat messages"
			>
				{#if chat.messagesLoading}
					<p class="text-muted-foreground">Loading chat…</p>
				{/if}
				<ChatMessages
					messages={chat.messages}
					failedIds={chat.failedIds}
					streamingId={chat.streamingMessageId}
					hasEarlier={chat.hasEarlierMessages}
					loadingEarlier={chat.messagesLoadingEarlier}
					onloadearlier={chat.loadEarlierMessages}
					onretry={chat.retry}
					ondiscard={chat.discard}
				/>
			</section>

			<!-- Outside the scrolling transcript, so it is always in view. -->
			{#if chat.error}
				<div
					class="flex shrink-0 items-center justify-between gap-2 px-3 pt-1"
					role="alert"
				>
					<p class="min-w-0 text-destructive">{chat.error}</p>
					{#if chat.canRetrySearch}
						<Button
							type="button"
							variant="ghost"
							size="xs"
							class="shrink-0 rounded-md"
							onclick={() => chat.retry()}
						>
							Retry
						</Button>
					{/if}
				</div>
			{/if}
			<div class="shrink-0 px-3 pt-1">
				<ChatInput
					bind:value={chat.draft}
					hasMessages={chat.hasMessages}
					busy={chat.replying}
					onsend={chat.send}
				/>
			</div>
			<footer class="flex items-center justify-end">
				<Tooltip.Root>
					<Tooltip.Trigger>
						{#snippet child({ props })}
							<div
								{...props}
								class="px-1.5 pb-1.5"
								aria-label="Window can be resized"
							>
								<Move3dIcon
									class="pointer-events-none size-3 -rotate-90 text-muted-foreground/60"
									aria-hidden="true"
								/>
							</div>
						{/snippet}
					</Tooltip.Trigger>
					<Tooltip.Content side="top" align="end">
						<p>Window can be resized</p>
					</Tooltip.Content>
				</Tooltip.Root>
			</footer>
		</Tooltip.Provider>
	</main>
{/if}
