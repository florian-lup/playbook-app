<script lang="ts">
	import { Button } from "$lib/components/ui/button/index.js";
	import type { ChatMessage } from "./chat.svelte";

	let {
		messages = [],
		hasEarlier = false,
		loadingEarlier = false,
		onloadearlier,
	}: {
		messages?: ChatMessage[];
		hasEarlier?: boolean;
		loadingEarlier?: boolean;
		onloadearlier?: () => void;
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
			<li
				class={[
					"max-w-[90%] rounded-2xl px-3 py-2 break-words whitespace-pre-wrap",
					message.role === "user"
						? "self-end bg-primary text-primary-foreground"
						: "self-start bg-muted text-foreground",
				]}
			>
				{message.content}
			</li>
		{/each}
	</ul>
{/if}
