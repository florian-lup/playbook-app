<script lang="ts">
  let email = $state("");
  let password = $state("");

  function handleSignIn(event: Event) {
    event.preventDefault();
    console.log("sign in", { email, password });
  }
</script>

<main class="m-0 flex min-h-screen flex-col items-center justify-center gap-4 p-6">
  <h1 class="text-2xl font-semibold text-foreground">Playbook</h1>
  <p class="text-muted-foreground">Sign in to continue</p>

  <form class="flex w-full max-w-xs flex-col gap-3" onsubmit={handleSignIn}>
    <input
      type="email"
      class="rounded-lg border border-input bg-background px-4 py-2.5 text-base text-foreground outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
      placeholder="Email"
      bind:value={email}
      autocomplete="email"
    />
    <input
      type="password"
      class="rounded-lg border border-input bg-background px-4 py-2.5 text-base text-foreground outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
      placeholder="Password"
      bind:value={password}
      autocomplete="current-password"
    />
    <button
      type="submit"
      class="cursor-pointer rounded-lg border border-transparent bg-primary px-4 py-2.5 text-base font-medium text-primary-foreground hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring/50"
    >
      Sign in
    </button>
  </form>
</main>
