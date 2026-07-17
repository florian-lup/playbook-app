<script lang="ts">
  import { onMount } from "svelte";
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
  <main class="m-0 flex flex-col gap-2 p-3 text-sm">
    <p class="font-medium text-foreground">Playbook Overlay</p>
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
  </main>
{/if}
