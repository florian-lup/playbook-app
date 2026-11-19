<script lang="ts">
	import { Button } from "$lib/components/ui/button/index.js";
	import type { ChatMessage } from "./chat.svelte";

	let {
		messages = [],
		failedIds,
		hasEarlier = false,
		loadingEarlier = false,
		onloadearlier,
		onretry,
		ondiscard,
	}: {
		messages?: ChatMessage[];
		/** Messages that could not be saved and wait for Retry or Discard. */
		failedIds?: ReadonlySet<string>;
		hasEarlier?: boolean;
		loadingEarlier?: boolean;
		onloadearlier?: () => void;
		/** Retries every unsent message in the chat, oldest first. */
		onretry?: () => void;
		ondiscard?: (id: string) => void;
	} = $props();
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
	<ul class="flex flex-col gap-3 py-1">
		{#each messages as message (message.id)}
			{@const failed = failedIds?.has(message.id) ?? false}
			{@const mine = message.role === "user"}
			<li
				class={[
					"flex max-w-[90%] min-w-0 flex-col gap-1",
					mine ? "items-end self-end" : "items-start self-start",
				]}
			>
				<p
					class={[
						"max-w-full rounded-2xl px-3 py-2 break-words whitespace-pre-wrap",
						mine
							? "bg-primary text-primary-foreground"
							: "bg-muted text-foreground",
						failed && "opacity-60",
					]}
				>{message.content}</p>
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
