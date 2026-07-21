<script lang="ts">
  import { onMount } from "svelte";
  import GripIcon from "@lucide/svelte/icons/grip";
  import Move3dIcon from "@lucide/svelte/icons/move-3d";
  import { errorMessage } from "$lib/auth/errors";
  import { ensureValidSession, signOut } from "$lib/auth/session";

  let ready = $state(false);
  let loading = $state(false);
  let error = $state<string | null>(null);

  onMount(() => {
    void (async () => {
      const session = await ensureValidSession();
      if (session) ready = true;
    })();
  });

  async function handleSignOut() {
    loading = true;
    error = null;
    try {
      await signOut();
    } catch (e) {
      error = errorMessage(e, "Failed to sign out");
    } finally {
      loading = false;
    }
  }
</script>

{#if ready}
  <main
    class="m-0 flex h-svh flex-col text-sm bg-background/70 text-foreground rounded-lg"
  >
    <header class="flex shrink-0 items-center justify-between px-3 py-2">
      <p class="font-medium text-foreground">Playbook Overlay</p>
      <div
        data-tauri-drag-region
        class="flex items-center rounded p-1 text-muted-foreground/60"
        aria-label="Drag to move window"
      >
        <GripIcon class="size-4 pointer-events-none" aria-hidden="true" />
      </div>
    </header>
    <div class="flex flex-1 flex-col gap-2 p-3 pt-0">
      <p class="text-muted-foreground">Overlay content goes here</p>
      <button
        type="button"
        class="cursor-pointer self-start rounded border border-input bg-background px-2 py-1 text-foreground hover:bg-primary/10 disabled:opacity-50"
        onclick={handleSignOut}
        disabled={loading}
      >
        {loading ? "Signing out…" : "Sign out"}
      </button>
      {#if error}
        <p class="text-destructive">{error}</p>
      {/if}
    </div>
    <footer class="flex shrink-0 items-center justify-end px-1 pb-1">
      <Move3dIcon
        class="size-3 -rotate-90 text-muted-foreground/60"
        aria-hidden="true"
      />
      <span class="sr-only">Window can be resized</span>
    </footer>
  </main>
{/if}
