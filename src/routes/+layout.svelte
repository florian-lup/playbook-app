<script lang="ts">
	import { onDestroy, onMount } from "svelte";
	import { startAuthListener } from "$lib/auth/session";
	import {
		applyMode,
		applyOverlayOpacity,
		applyTheme,
		loadMode,
		loadOverlayOpacity,
		loadTheme,
	} from "$lib/settings/store";
	import "../app.css";

	let { children } = $props();

	const stopAuthListener = startAuthListener();
	onDestroy(stopAuthListener);

	onMount(() => {
		void (async () => {
			const [mode, theme, overlayOpacity] = await Promise.all([
				loadMode(),
				loadTheme(),
				loadOverlayOpacity(),
			]);
			applyMode(mode);
			applyTheme(theme);
			applyOverlayOpacity(overlayOpacity);
		})();
	});
</script>

{@render children()}
