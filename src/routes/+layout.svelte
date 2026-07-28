<script lang="ts">
	import { onDestroy, onMount } from "svelte";
	import { startAuthListener } from "$lib/auth/session";
	import { applyTheme, loadTheme } from "$lib/settings/store";
	import "../app.css";

	let { children } = $props();

	const stopAuthListener = startAuthListener();
	onDestroy(stopAuthListener);

	onMount(() => {
		void (async () => {
			applyTheme(await loadTheme());
		})();
	});
</script>

{@render children()}
