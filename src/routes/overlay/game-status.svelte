<script lang="ts">
	import { onMount } from "svelte";
	import * as Tooltip from "$lib/components/ui/tooltip/index.js";
	import { displayLabel, getDetectedGame, type DetectedGame } from "$lib/game";

	const POLL_MS = 3000;

	let game = $state.raw<DetectedGame | null>(null);

	onMount(() => {
		let cancelled = false;

		async function refresh() {
			try {
				const next = await getDetectedGame();
				if (!cancelled) game = next;
			} catch {
				if (!cancelled) game = null;
			}
		}

		void refresh();
		const id = setInterval(() => void refresh(), POLL_MS);

		return () => {
			cancelled = true;
			clearInterval(id);
		};
	});

	const label = $derived(game ? displayLabel(game) : null);
</script>

{#if label}
	<Tooltip.Root>
		<Tooltip.Trigger>
			{#snippet child({ props })}
				<span
					{...props}
					class="min-w-0 truncate text-xs text-muted-foreground"
				>
					{label}
				</span>
			{/snippet}
		</Tooltip.Trigger>
		<Tooltip.Content side="bottom">
			<p>{label}</p>
		</Tooltip.Content>
	</Tooltip.Root>
{/if}
