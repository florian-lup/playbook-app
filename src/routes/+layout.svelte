<script lang="ts">
	import { onDestroy, onMount } from "svelte";
	import { startAuthListener } from "$lib/auth/session";
	import {
		applyOverlayOpacity,
		applyTheme,
		loadOverlayOpacity,
		loadTheme,
	} from "$lib/settings/store";
	import "../app.css";

	let { children } = $props();

	const stopAuthListener = startAuthListener();
	onDestroy(stopAuthListener);

	onMount(() => {
		void (async () => {
			const [theme, overlayOpacity] = await Promise.all([
				loadTheme(),
				loadOverlayOpacity(),
			]);
			applyTheme(theme);
			applyOverlayOpacity(overlayOpacity);
		})();
	});
</script>

{@render children()}
