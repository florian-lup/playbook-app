<script lang="ts">
  import { onDestroy } from "svelte";
  import { startAuthListener } from "$lib/auth/session";
  import "../app.css";

  let { children } = $props();

  const stopAuthListener = startAuthListener();
  onDestroy(stopAuthListener);
</script>

{@render children()}
