<script lang="ts">
	import { onDestroy, onMount } from "svelte";
	import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
	import { startAuthListener } from "$lib/auth/session";
	import {
		applyMode,
		applyOverlayOpacity,
		applyTheme,
		applyTransparentChatBubbles,
		loadMode,
		loadOverlayOpacity,
		loadTheme,
		loadTransparentChatBubbles,
	} from "$lib/settings/appearance";
	import "../app.css";

	let { children } = $props();

	const stopAuthListener = startAuthListener();
	onDestroy(stopAuthListener);

	onMount(() => {
		// Appearance settings are overlay-only. Other windows (auth) keep the
		// defaults baked into app.html / app.css and never touch the store.
		if (getCurrentWebviewWindow().label !== "overlay") return;

		void (async () => {
			const [mode, theme, overlayOpacity, transparentChatBubbles] =
				await Promise.all([
					loadMode(),
					loadTheme(),
					loadOverlayOpacity(),
					loadTransparentChatBubbles(),
				]);
			applyMode(mode);
			applyTheme(theme);
			applyOverlayOpacity(overlayOpacity);
			applyTransparentChatBubbles(transparentChatBubbles);
		})();
	});
</script>

{@render children()}
