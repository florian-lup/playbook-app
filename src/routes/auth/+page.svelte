<script lang="ts">
  import { onMount } from "svelte";
  import { errorMessage } from "$lib/auth/errors";
  import {
    redirectIfAuthenticated,
    sendEmailOtp,
    verifyEmailOtp,
  } from "$lib/auth/session";

  const OTP_EXPIRY_SECONDS = 5 * 60;

  let email = $state("");
  let otp = $state("");
  let step = $state<"email" | "otp">("email");
  let loading = $state(false);
  let error = $state<string | null>(null);
  let expiresAt = $state<number | null>(null);
  let remainingSeconds = $state(0);

  onMount(() => {
    void redirectIfAuthenticated();
  });

  let expiryLabel = $derived(
    remainingSeconds > 0
      ? `Expires in ${Math.floor(remainingSeconds / 60)}:${String(remainingSeconds % 60).padStart(2, "0")}`
      : "Expired",
  );

  $effect(() => {
    if (step !== "otp" || expiresAt === null) {
      remainingSeconds = 0;
      return;
    }

    const deadline = expiresAt;

    function tick() {
      remainingSeconds = Math.max(0, Math.ceil((deadline - Date.now()) / 1000));
    }

    tick();
    const interval = setInterval(tick, 1000);

    return () => clearInterval(interval);
  });

  async function handleSendCode(event: Event) {
    event.preventDefault();
    loading = true;
    error = null;
    try {
      await sendEmailOtp(email);
      expiresAt = Date.now() + OTP_EXPIRY_SECONDS * 1000;
      step = "otp";
    } catch (e) {
      error = errorMessage(e, "Failed to send code");
    } finally {
      loading = false;
    }
  }

  async function handleVerify(event: Event) {
    event.preventDefault();
    loading = true;
    error = null;
    try {
      await verifyEmailOtp(email, otp);
    } catch (e) {
      error = errorMessage(e, "Failed to verify code");
    } finally {
      loading = false;
    }
  }

  function useDifferentEmail() {
    step = "email";
    otp = "";
    error = null;
    expiresAt = null;
  }
</script>

<main
  class="m-0 flex min-h-screen flex-col items-center justify-center gap-4 p-6"
>
  <h1 class="text-2xl font-semibold text-foreground">Playbook</h1>
  <p class="text-muted-foreground">Sign in with your email</p>

  {#if step === "email"}
    <form class="flex w-full max-w-xs flex-col gap-3" onsubmit={handleSendCode}>
      <input
        type="email"
        class="rounded-lg border border-input bg-background px-4 py-2.5 text-base text-foreground outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
        placeholder="Email"
        bind:value={email}
        autocomplete="email"
        required
        disabled={loading}
      />
      <button
        type="submit"
        class="cursor-pointer rounded-lg border border-transparent bg-primary px-4 py-2.5 text-base font-medium text-primary-foreground hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring/50 disabled:opacity-50"
        disabled={loading}
      >
        {loading ? "Sending…" : "Send code"}
      </button>
    </form>
  {:else}
    <form class="flex w-full max-w-xs flex-col gap-3" onsubmit={handleVerify}>
      <p class="text-sm text-muted-foreground">Code sent to {email}</p>
      <p class="text-sm text-muted-foreground">{expiryLabel}</p>
      <input
        type="text"
        class="rounded-lg border border-input bg-background px-4 py-2.5 text-base text-foreground outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
        placeholder="One-time code"
        bind:value={otp}
        autocomplete="one-time-code"
        inputmode="numeric"
        required
        disabled={loading}
      />
      <button
        type="submit"
        class="cursor-pointer rounded-lg border border-transparent bg-primary px-4 py-2.5 text-base font-medium text-primary-foreground hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring/50 disabled:opacity-50"
        disabled={loading}
      >
        {loading ? "Verifying…" : "Verify"}
      </button>
      <button
        type="button"
        class="cursor-pointer text-sm text-muted-foreground hover:text-foreground disabled:opacity-50"
        onclick={useDifferentEmail}
        disabled={loading}
      >
        Use a different email
      </button>
    </form>
  {/if}

  {#if error}
    <p class="max-w-xs text-center text-sm text-destructive">{error}</p>
  {/if}
</main>
