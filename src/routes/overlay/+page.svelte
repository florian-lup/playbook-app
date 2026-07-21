<script lang="ts">
  import { onMount } from "svelte";
  import GripIcon from "@lucide/svelte/icons/grip";
  import Move3dIcon from "@lucide/svelte/icons/move-3d";
  import SquarePenIcon from "@lucide/svelte/icons/square-pen";
  import { Button } from "$lib/components/ui/button/index.js";
  import { errorMessage } from "$lib/auth/errors";
  import { ensureValidSession, signOut } from "$lib/auth/session";
  import ChatInput from "./chat/chat-input.svelte";
  import ChatMessages, { type ChatMessage } from "./chat/chat-messages.svelte";

  let ready = $state(false);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let messages = $state<ChatMessage[]>([]);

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

  function handleNewChat() {
    messages = [];
    error = null;
  }

  function handleSend(content: string) {
    messages.push({
      id: crypto.randomUUID(),
      role: "user",
      content,
    });
  }
</script>

{#if ready}
  <main
    class="m-0 flex h-svh flex-col overflow-hidden rounded-lg bg-background/70 text-sm text-foreground"
  >
    <header class="flex shrink-0 items-center justify-between px-3 py-2">
      <p class="font-medium text-foreground">Playbook</p>
      <div class="flex items-center gap-1">
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          class="rounded-lg"
          aria-label="New chat"
          disabled={messages.length === 0}
          onclick={handleNewChat}
        >
          <SquarePenIcon />
        </Button>
        <button
          type="button"
          class="cursor-pointer rounded px-1.5 py-0.5 text-xs text-muted-foreground hover:text-foreground disabled:opacity-50"
          onclick={handleSignOut}
          disabled={loading}
        >
          {loading ? "Signing out…" : "Sign out"}
        </button>
        <div
          data-tauri-drag-region
          class="flex items-center rounded p-1 text-muted-foreground/60"
          aria-label="Drag to move window"
        >
          <GripIcon class="pointer-events-none size-4" aria-hidden="true" />
        </div>
      </div>
    </header>

    <section
      class="flex min-h-0 flex-1 flex-col overflow-y-auto overscroll-contain px-3"
      aria-label="Chat messages"
    >
      {#if error}
        <p class="text-destructive">{error}</p>
      {/if}
      <ChatMessages {messages} />
    </section>

    <div class="flex shrink-0 flex-col gap-1 px-3 pb-1">
      <ChatInput hasMessages={messages.length > 0} onsend={handleSend} />
      <footer class="flex items-center justify-end">
        <Move3dIcon
          class="size-3 -rotate-90 text-muted-foreground/60"
          aria-hidden="true"
        />
        <span class="sr-only">Window can be resized</span>
      </footer>
    </div>
  </main>
{/if}
