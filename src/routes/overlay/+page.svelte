<script lang="ts">
  function handleSignOut() {
    // stub
  }
</script>

<main class="m-0 flex flex-col gap-2 p-3 text-sm">
  <p class="font-medium text-foreground">Playbook Overlay</p>
  <p class="text-muted-foreground">Overlay content goes here</p>
  <button
    type="button"
    class="cursor-pointer self-start rounded border border-input bg-background px-2 py-1 text-foreground hover:bg-primary/10"
    onclick={handleSignOut}
  >
    Sign out
  </button>
</main>
