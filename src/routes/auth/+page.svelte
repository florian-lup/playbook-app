<script lang="ts">
	import { onMount } from "svelte";
	import LoginForm from "$lib/components/login-form.svelte";
	import OtpForm from "$lib/components/otp-form.svelte";
	import {
		OTP_EXPIRY_SECONDS,
		redirectIfAuthenticated,
	} from "$lib/auth/session";

	let step = $state<"email" | "otp">("email");
	let email = $state("");
	let expiresAt = $state<number | null>(null);

	function handleSent(sentEmail: string) {
		email = sentEmail;
		expiresAt = Date.now() + OTP_EXPIRY_SECONDS * 1000;
		step = "otp";
	}

	function handleBack() {
		step = "email";
		email = "";
		expiresAt = null;
	}

	onMount(() => {
		void redirectIfAuthenticated();
	});
</script>

<main
	class="relative m-0 flex min-h-screen flex-col items-center justify-center gap-4 bg-cover bg-center bg-no-repeat p-6"
	style="background-image: url('/fantasy-landscape.webp');"
>
	<div class="absolute inset-0 bg-black/5"></div>

	<div class="relative z-10 flex w-full max-w-sm flex-col items-center">
		{#if step === "email"}
			<LoginForm onsent={handleSent} />
		{:else if expiresAt !== null}
			<OtpForm {email} bind:expiresAt onback={handleBack} />
		{/if}
	</div>
</main>
