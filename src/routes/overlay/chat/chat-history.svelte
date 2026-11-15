<script lang="ts">
	import HistoryIcon from "@lucide/svelte/icons/history";
	import Trash2Icon from "@lucide/svelte/icons/trash-2";
	import { Button, buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Dialog from "$lib/components/ui/dialog/index.js";
	import { cn } from "$lib/utils.js";
	import type { ConversationSummary } from "./persistence";

	let {
		conversations = [],
		activeId = null,
		loading = false,
		loadingMore = false,
		hasMore = false,
		onselect,
		ondelete,
		onrefresh,
		onloadmore,
	}: {
		conversations?: ConversationSummary[];
		activeId?: string | null;
		loading?: boolean;
		loadingMore?: boolean;
		hasMore?: boolean;
		onselect?: (id: string) => void;
		ondelete?: (id: string) => void;
		onrefresh?: () => void | Promise<void>;
		onloadmore?: () => void;
	} = $props();

	let open = $state(false);
	let opening = false;

	async function showHistory() {
		if (opening) return;
		opening = true;
		try {
			// The first open of a session has no rows yet. Wait for them so the
			// dialog does not flash the empty state and then swap in the list.
			if (conversations.length === 0) {
				await onrefresh?.();
			} else {
				void onrefresh?.();
			}
			open = true;
		} finally {
			opening = false;
		}
	}

	function dayLabel(iso: string): string {
		const date = new Date(iso);
		if (Number.isNaN(date.getTime())) return "Older";

		const today = new Date();
		today.setHours(0, 0, 0, 0);
		const day = new Date(date);
		day.setHours(0, 0, 0, 0);
		const diffDays = Math.round(
			(today.getTime() - day.getTime()) / 86_400_000,
		);
		if (diffDays === 0) return "Today";
		if (diffDays === 1) return "Yesterday";
		return date.toLocaleDateString(undefined, {
			month: "short",
			day: "numeric",
			year: date.getFullYear() === today.getFullYear() ? undefined : "numeric",
		});
	}

	function formatTime(iso: string): string {
		const date = new Date(iso);
		if (Number.isNaN(date.getTime())) return "";
		return date.toLocaleTimeString(undefined, {
			hour: "numeric",
			minute: "2-digit",
		});
	}

	const groups = $derived.by(() => {
		const grouped = new Map<string, ConversationSummary[]>();
		for (const conversation of conversations) {
			const label = dayLabel(conversation.updatedAt);
			const group = grouped.get(label);
			if (group) group.push(conversation);
			else grouped.set(label, [conversation]);
		}
		return [...grouped.entries()];
	});

	function select(id: string) {
		open = false;
		if (id === activeId) return;
		onselect?.(id);
	}
</script>

<Dialog.Root bind:open>
	<Button
		type="button"
		variant="ghost"
		size="icon-sm"
		class="rounded-md"
		aria-label="Chat history"
		disabled={loading && conversations.length === 0}
		onclick={showHistory}
	>
		<HistoryIcon />
	</Button>
	<Dialog.Content
		class="max-h-[calc(100%-2rem)] min-w-0 overflow-x-hidden overflow-y-auto rounded-lg shadow-none ring-0 chat-scrollbar"
	>
		<Dialog.Header>
			<Dialog.Title>Chat history</Dialog.Title>
			<Dialog.Description>Open a previous conversation.</Dialog.Description>
		</Dialog.Header>

		{#if loading && conversations.length === 0}
			<p class="text-muted-foreground text-sm">Loading chats…</p>
		{:else if conversations.length === 0}
			<p class="text-muted-foreground text-sm">
				No chats yet. Send a message to start one.
			</p>
		{:else}
			<div class="flex min-w-0 flex-col gap-3">
				{#each groups as [label, items] (label)}
					<section class="flex min-w-0 flex-col gap-1" aria-label={label}>
						<h3 class="text-muted-foreground px-2 text-xs font-medium">
							{label}
						</h3>
						{#each items as conversation (conversation.id)}
							<div
								class={cn(
									buttonVariants({
										variant:
											conversation.id === activeId ? "secondary" : "ghost",
									}),
									"h-auto w-full min-w-0 justify-start gap-1 rounded-md px-2 py-1.5",
								)}
							>
								<button
									type="button"
									class="flex min-w-0 flex-1 flex-col items-start gap-0.5 overflow-hidden text-left"
									aria-current={conversation.id === activeId
										? "true"
										: undefined}
									onclick={() => select(conversation.id)}
								>
									<span class="w-full truncate text-sm font-medium">
										{conversation.title}
									</span>
									<span class="text-muted-foreground text-xs font-normal">
										{formatTime(conversation.updatedAt)}
									</span>
								</button>
								<Button
									type="button"
									variant="ghost"
									size="icon-sm"
									class="text-muted-foreground -mr-1 shrink-0 rounded-md"
									aria-label="Delete {conversation.title}"
									onclick={() => ondelete?.(conversation.id)}
								>
									<Trash2Icon />
								</Button>
							</div>
						{/each}
					</section>
				{/each}
			</div>
			{#if hasMore}
				<Button
					type="button"
					variant="outline"
					size="sm"
					class="w-full rounded-md"
					disabled={loadingMore}
					onclick={() => onloadmore?.()}
				>
					{loadingMore ? "Loading…" : "Load more"}
				</Button>
			{/if}
		{/if}
	</Dialog.Content>
</Dialog.Root>
