<script lang="ts">
	import { Button } from "$lib/components/ui/button/index.js";
	import type { ChatMessage } from "./chat.svelte";
	import ChatMarkdown from "./chat-markdown.svelte";

	let list = $state<HTMLUListElement | null>(null);
	/** Follow new text only while the reader is already at the bottom. */
	let followLatest = true;
	/** Last row that already pulled the view down. A later token must not. */
	let pinnedTo = "";

	let {
		messages = [],
		failedIds,
		streamingId = null,
		hasEarlier = false,
		loadingEarlier = false,
		onloadearlier,
		onretry,
		ondiscard,
	}: {
		messages?: ChatMessage[];
		/** Messages that could not be saved and wait for Retry or Discard. */
		failedIds?: ReadonlySet<string>;
		/** Assistant message that is still receiving tokens. */
		streamingId?: string | null;
		hasEarlier?: boolean;
		loadingEarlier?: boolean;
		onloadearlier?: () => void;
		/** Retries every unsent message in the chat, oldest first. */
		onretry?: () => void;
		ondiscard?: (id: string) => void;
	} = $props();

	function transcriptScroller(): HTMLElement | null {
		const scroller = list?.parentElement;
		return scroller instanceof HTMLElement ? scroller : null;
	}

	function atBottom(scroller: HTMLElement): boolean {
		return (
			scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 16
		);
	}

	function pin(scroller: HTMLElement) {
		scroller.scrollTop = scroller.scrollHeight;
	}

	// Only a real gesture releases the bottom. The reply growing, and our own
	// scroll-to-bottom, also emit scroll events and must not count.
	$effect(() => {
		const scroller = transcriptScroller();
		if (!scroller) return;
		let fromUser = false;
		const arm = () => {
			fromUser = true;
		};
		const onPointerDown = (event: PointerEvent) => {
			const rect = scroller.getBoundingClientRect();
			if (event.clientX >= rect.left + scroller.clientWidth) arm();
		};
		const onScroll = () => {
			if (!fromUser) return;
			fromUser = false;
			followLatest = atBottom(scroller);
		};
		scroller.addEventListener("wheel", arm, { passive: true });
		scroller.addEventListener("touchstart", arm, { passive: true });
		scroller.addEventListener("keydown", arm);
		scroller.addEventListener("pointerdown", onPointerDown);
		scroller.addEventListener("scroll", onScroll, { passive: true });
		return () => {
			scroller.removeEventListener("wheel", arm);
			scroller.removeEventListener("touchstart", arm);
			scroller.removeEventListener("keydown", arm);
			scroller.removeEventListener("pointerdown", onPointerDown);
			scroller.removeEventListener("scroll", onScroll);
		};
	});

	// A new row starts at the bottom. While the reader stays there, a growing
	// reply keeps the latest line in view.
	$effect(() => {
		const lastId = messages.at(-1)?.id;
		const streamed =
			messages.find((message) => message.id === streamingId)?.content.length ??
			0;
		const scroller = transcriptScroller();
		if (!list || !scroller || !lastId) return;
		if (lastId !== pinnedTo) {
			pinnedTo = lastId;
			followLatest = true;
		}
		if (!followLatest) return;
		void streamed;
		const frame = requestAnimationFrame(() => {
			if (followLatest) pin(scroller);
		});
		const observer = new ResizeObserver(() => {
			if (followLatest) pin(scroller);
		});
		observer.observe(list);
		return () => {
			cancelAnimationFrame(frame);
			observer.disconnect();
		};
	});
</script>

{#if hasEarlier}
	<Button
		type="button"
		variant="outline"
		size="sm"
		class="mt-1 w-full rounded-md"
		disabled={loadingEarlier}
		onclick={() => onloadearlier?.()}
	>
		{loadingEarlier ? "Loading…" : "Load earlier messages"}
	</Button>
{/if}

{#if messages.length > 0}
	<ul bind:this={list} class="flex flex-col gap-3 py-1">
		{#each messages as message (message.id)}
			{@const failed = failedIds?.has(message.id) ?? false}
			{@const mine = message.role === "user"}
			{@const streaming = !mine && message.id === streamingId}
			<li
				class={[
					"flex min-w-0 flex-col gap-1",
					mine ? "max-w-[90%] items-end self-end" : "w-full",
				]}
			>
				<div
					class={[
						"min-w-0 rounded-2xl px-3 py-2 break-words",
						mine
							? "chat-bubble-user max-w-full bg-primary text-primary-foreground"
							: "chat-bubble-assistant w-full bg-muted text-foreground",
						failed && "opacity-60",
					]}
					aria-busy={streaming || undefined}
				>
					{#if mine}
						<p class="whitespace-pre-wrap">{message.content}</p>
					{:else}
						<ChatMarkdown content={message.content} {streaming} />
					{/if}
				</div>
				{#if failed}
					<div class="flex items-center gap-1 text-xs">
						<span class="text-destructive" role="status">
							{mine ? "Not sent" : "Not saved"}
						</span>
						<Button
							type="button"
							variant="ghost"
							size="xs"
							class="rounded-md"
							onclick={() => onretry?.()}
						>
							Retry
						</Button>
						<Button
							type="button"
							variant="ghost"
							size="xs"
							class="text-muted-foreground rounded-md"
							onclick={() => ondiscard?.(message.id)}
						>
							Discard
						</Button>
					</div>
				{/if}
			</li>
		{/each}
	</ul>
{/if}
