<script lang="ts">
	import { onDestroy, onMount } from "svelte";
	import { startAuthListener } from "$lib/auth/session";
	import {
		applyMode,
		applyOverlayOpacity,
		loadMode,
		loadOverlayOpacity,
	} from "$lib/settings/store";
	import "../app.css";

	let { children } = $props();

	const stopAuthListener = startAuthListener();
	onDestroy(stopAuthListener);

	onMount(() => {
		void (async () => {
			const [mode, overlayOpacity] = await Promise.all([
				loadMode(),
				loadOverlayOpacity(),
			]);
			applyMode(mode);
			applyOverlayOpacity(overlayOpacity);
		})();
	});
</script>

{@render children()}
