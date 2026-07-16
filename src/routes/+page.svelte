<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let name = $state("");
  let greetMsg = $state("");

  async function greet(event: Event) {
    event.preventDefault();
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    greetMsg = await invoke("greet", { name });
  }
</script>

<main
  class="m-0 flex flex-col items-center justify-center gap-4 pt-[10vh] text-center"
>
  <h1 class="text-2xl font-semibold text-foreground">
    Welcome to Tauri + Svelte
  </h1>

  <div class="flex justify-center gap-2">
    <a
      href="https://vite.dev"
      target="_blank"
      class="font-medium text-primary no-underline hover:text-primary/80"
    >
      <img
        src="/vite.svg"
        class="h-24 p-6 transition-[filter] duration-700 will-change-[filter] hover:drop-shadow-lg"
        alt="Vite Logo"
      />
    </a>
    <a
      href="https://tauri.app"
      target="_blank"
      class="font-medium text-primary no-underline hover:text-primary/80"
    >
      <img
        src="/tauri.svg"
        class="h-24 p-6 transition-[filter] duration-700 will-change-[filter] hover:drop-shadow-lg"
        alt="Tauri Logo"
      />
    </a>
    <a
      href="https://svelte.dev"
      target="_blank"
      class="font-medium text-primary no-underline hover:text-primary/80"
    >
      <img
        src="/svelte.svg"
        class="h-24 p-6 transition-[filter] duration-700 will-change-[filter] hover:drop-shadow-lg"
        alt="SvelteKit Logo"
      />
    </a>
  </div>
  <p class="text-muted-foreground">
    Click on the Tauri, Vite, and SvelteKit logos to learn more.
  </p>

  <form class="flex justify-center gap-2" onsubmit={greet}>
    <input
      id="greet-input"
      class="rounded-lg border border-input bg-background px-4 py-2.5 text-base font-medium text-foreground shadow-sm outline-none transition-[border-color] duration-250 focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
      placeholder="Enter a name..."
      bind:value={name}
    />
    <button
      type="submit"
      class="cursor-pointer rounded-lg border border-transparent bg-primary px-4 py-2.5 text-base font-medium text-primary-foreground shadow-sm outline-none transition-[border-color,background-color] duration-250 hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring/50 active:bg-primary/80"
    >
      Greet
    </button>
  </form>
  <p class="text-foreground">{greetMsg}</p>
</main>
