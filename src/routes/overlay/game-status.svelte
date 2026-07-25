<script lang="ts">
	import { onMount } from "svelte";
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
	<span class="min-w-0 truncate text-xs text-muted-foreground" title={label}>
		{label}
	</span>
{/if}
