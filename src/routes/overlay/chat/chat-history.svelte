<script lang="ts">
	import HistoryIcon from "@lucide/svelte/icons/history";
	import Trash2Icon from "@lucide/svelte/icons/trash-2";
	import { Button, buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Tooltip from "$lib/components/ui/tooltip/index.js";
	import * as Dialog from "$lib/components/ui/dialog/index.js";
	import { Separator } from "$lib/components/ui/separator/index.js";
	import { Spinner } from "$lib/components/ui/spinner/index.js";
	import { cn } from "$lib/utils.js";
	import type { ConversationSummary } from "./persistence";

	let {
		conversations = [],
		activeId = null,
		loading = false,
		loadingMore = false,
		hasMore = false,
		loaded = false,
		error = null,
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
		loaded?: boolean;
		error?: string | null;
		onselect?: (id: string) => void;
		ondelete?: (id: string) => void;
		onrefresh?: () => void | Promise<void>;
		onloadmore?: () => void;
	} = $props();

	let open = $state(false);
	let opening = false;
	/**
	 * Local midnight that "Today" and "Yesterday" are measured from.
	 * Restamped on each open, because the list outlives the day it was loaded.
	 */
	let todayStart = $state(startOfDay(new Date()));

	async function showHistory() {
		if (opening || loading) return;
		opening = true;
		try {
			// The first click loads the first page. Later opens reuse the list
			// already in memory and only drop a stale error.
			await onrefresh?.();
			if (loaded || error) {
				todayStart = startOfDay(new Date());
				open = true;
			}
		} finally {
			opening = false;
		}
	}

	function startOfDay(date: Date): number {
		return new Date(
			date.getFullYear(),
			date.getMonth(),
			date.getDate(),
		).getTime();
	}

	function dayLabel(iso: string): string {
		const date = new Date(iso);
		if (Number.isNaN(date.getTime())) return "Older";

		const diffDays = Math.round((todayStart - startOfDay(date)) / 86_400_000);
		if (diffDays === 0) return "Today";
		if (diffDays === 1) return "Yesterday";
		const thisYear = new Date(todayStart).getFullYear();
		return date.toLocaleDateString(undefined, {
			month: "short",
			day: "numeric",
			year: date.getFullYear() === thisYear ? undefined : "numeric",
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

	/** How long a delete button stays armed before it goes back to normal. */
	const DELETE_CONFIRM_MS = 3000;

	/** A confirming click sooner than this is treated as an accidental double-click. */
	const DELETE_DOUBLE_CLICK_MS = 400;

	/** The chat whose delete button was clicked once and now asks to confirm. */
	let confirmingId = $state<string | null>(null);
	let confirmTimer: ReturnType<typeof setTimeout> | undefined;
	let armedAt = 0;

	function cancelDeleteConfirm() {
		clearTimeout(confirmTimer);
		confirmingId = null;
	}

	/** First click arms the button, a second click on the same chat deletes it. */
	function requestDelete(id: string) {
		if (confirmingId === id) {
			if (Date.now() - armedAt < DELETE_DOUBLE_CLICK_MS) return;
			cancelDeleteConfirm();
			ondelete?.(id);
			return;
		}
		clearTimeout(confirmTimer);
		confirmingId = id;
		armedAt = Date.now();
		confirmTimer = setTimeout(cancelDeleteConfirm, DELETE_CONFIRM_MS);
	}

	function select(id: string) {
		cancelDeleteConfirm();
		open = false;
		if (id === activeId) return;
		onselect?.(id);
	}
</script>

{#snippet loadMore()}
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
{/snippet}

<Dialog.Root
	bind:open
	onOpenChange={(isOpen) => {
		if (!isOpen) cancelDeleteConfirm();
	}}
>
	{#if loading}
		<span
			class="inline-flex size-7 items-center justify-center"
			role="status"
			aria-label="Fetching conversations"
		>
			<Spinner aria-hidden="true" />
		</span>
	{:else}
		<Tooltip.Root>
			<Tooltip.Trigger
				type="button"
				class={cn(
					buttonVariants({ variant: "ghost", size: "icon-sm" }),
					"rounded-md",
				)}
				aria-label="Chat history"
				onclick={showHistory}
			>
				<HistoryIcon />
			</Tooltip.Trigger>
			<Tooltip.Content side="bottom">
				<p>Chat history</p>
			</Tooltip.Content>
		</Tooltip.Root>
	{/if}
	<Dialog.Content
		class="max-h-[calc(100%-2rem)] min-w-0 overflow-x-hidden overflow-y-auto rounded-lg shadow-none ring-0 chat-scrollbar"
	>
		<Dialog.Header>
			<Dialog.Title>Chat history</Dialog.Title>
			<Dialog.Description>Open a previous conversation.</Dialog.Description>
		</Dialog.Header>

		{#if loadingMore && conversations.length === 0}
			<div
				class="flex items-center justify-center py-2"
				role="status"
				aria-label="Loading more chats"
			>
				<Spinner aria-hidden="true" />
			</div>
		{:else if conversations.length === 0}
			{#if error}
				<p class="text-destructive text-sm">{error}</p>
			{:else}
				<p class="text-muted-foreground text-sm">
					No chats yet. Send a message to start one.
				</p>
			{/if}
			{@render loadMore()}
		{:else}
			<div class="flex min-w-0 flex-col gap-3">
				{#each groups as [label, items] (label)}
					<section class="flex min-w-0 flex-col gap-1" aria-label={label}>
						<h3 class="text-muted-foreground px-2 text-xs font-medium">
							{label}
						</h3>
						<Separator />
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
									<span
										class="text-muted-foreground/60 w-full truncate text-xs font-normal"
									>
										{formatTime(conversation.updatedAt)}
										{#if conversation.gameName}
											· {conversation.gameName}
										{/if}
									</span>
								</button>
								<!-- One button for both states, so keyboard focus survives arming it. -->
								<Button
									type="button"
									variant={confirmingId === conversation.id
										? "destructive"
										: "ghost"}
									size={confirmingId === conversation.id ? "sm" : "icon-sm"}
									class={cn(
										"-mr-1 shrink-0 rounded-md",
										confirmingId !== conversation.id &&
											"text-muted-foreground hover:bg-transparent dark:hover:bg-transparent",
									)}
									aria-label={confirmingId === conversation.id
										? `Confirm deleting ${conversation.title}`
										: `Delete ${conversation.title}`}
									onclick={() => requestDelete(conversation.id)}
								>
									{#if confirmingId === conversation.id}
										Delete?
									{:else}
										<Trash2Icon />
									{/if}
								</Button>
							</div>
						{/each}
					</section>
				{/each}
			</div>
			{#if error}
				<p class="text-destructive text-sm">{error}</p>
			{/if}
			{@render loadMore()}
		{/if}
	</Dialog.Content>
</Dialog.Root>
