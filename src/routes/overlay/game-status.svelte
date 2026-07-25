<script lang="ts">
	import { onMount } from "svelte";
	import { getDetectedGame, type DetectedGame } from "$lib/game";

	const POLL_MS = 3000;

	let game = $state<DetectedGame | null>(null);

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
</script>

{#if game}
	<span
		class="min-w-0 truncate text-xs text-muted-foreground"
		title={game.displayLabel}
	>
		{game.displayLabel}
	</span>
{/if}
