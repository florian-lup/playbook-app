<script lang="ts">
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Card from "$lib/components/ui/card/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import * as InputOTP from "$lib/components/ui/input-otp/index.js";
	import { errorMessage } from "$lib/auth/errors";
	import {
		OTP_EXPIRY_SECONDS,
		sendEmailOtp,
		verifyEmailOtp,
	} from "$lib/auth/session";
	import { WindowSwitchError } from "$lib/auth/window";

	let {
		email,
		expiresAt = $bindable(),
		onback,
	}: {
		email: string;
		expiresAt: number;
		onback: () => void;
	} = $props();

	const id = $props.id();

	const OTP_LENGTH = 6;

	let otp = $state("");
	let loading = $state(false);
	let resending = $state(false);
	let error = $state<string | null>(null);
	let remainingSeconds = $state(0);

	let expiryLabel = $derived(
		remainingSeconds > 0
			? `Expires in ${Math.floor(remainingSeconds / 60)}:${String(remainingSeconds % 60).padStart(2, "0")}`
			: "Expired",
	);

	/**
	 * A complete code that has not run out, with no request in flight.
	 * Verifying while a new code is being sent would test the old one.
	 */
	let canVerify = $derived(
		otp.length === OTP_LENGTH &&
			remainingSeconds > 0 &&
			!loading &&
			!resending,
	);

	$effect(() => {
		const deadline = expiresAt;

		function tick() {
			remainingSeconds = Math.max(0, Math.ceil((deadline - Date.now()) / 1000));
		}

		tick();
		const interval = setInterval(tick, 1000);

		return () => clearInterval(interval);
	});

	async function handleVerify(event: Event) {
		event.preventDefault();
		// The button is disabled then, but Enter in the code field still submits.
		if (!canVerify) return;
		loading = true;
		error = null;
		try {
			await verifyEmailOtp(email, otp);
		} catch (e) {
			error = errorMessage(
				e,
				// The code was accepted, so asking for it again would not help.
				e instanceof WindowSwitchError
					? "You're signed in, but Playbook couldn't open. Restart the app to continue."
					: "Failed to verify code",
			);
		} finally {
			loading = false;
		}
	}

	async function handleResend(event: MouseEvent) {
		event.preventDefault();
		// A new code replaces the one a running verify is testing.
		if (resending || loading) return;
		resending = true;
		error = null;
		try {
			await sendEmailOtp(email);
			otp = "";
			expiresAt = Date.now() + OTP_EXPIRY_SECONDS * 1000;
		} catch (e) {
			error = errorMessage(e, "Failed to resend code");
		} finally {
			resending = false;
		}
	}
</script>

<Card.Root class="w-full max-w-sm bg-background/70 ring-0">
	<Card.Header>
		<Card.Title>Enter verification code</Card.Title>
		<Card.Description>
			<span class="block">Code sent to {email}</span>
			<span class="block font-bold text-destructive">
				{expiryLabel}
			</span>
		</Card.Description>
	</Card.Header>
	<Card.Content>
		<form onsubmit={handleVerify}>
			<Field.Group>
				<Field.Field>
					<Field.Label for="otp-{id}">Verification code</Field.Label>
					<InputOTP.Root
						maxlength={OTP_LENGTH}
						id="otp-{id}"
						bind:value={otp}
						disabled={loading}
						required
					>
						{#snippet children({ cells })}
							<InputOTP.Group
								class="gap-2.5 *:data-[slot=input-otp-slot]:rounded-md *:data-[slot=input-otp-slot]:border"
							>
								{#each cells as cell (cell)}
									<InputOTP.Slot {cell} />
								{/each}
							</InputOTP.Group>
						{/snippet}
					</InputOTP.Root>
					<Field.Description>
						Enter the {OTP_LENGTH}-digit code sent to your email.
					</Field.Description>
					<Field.Error errors={error ? [{ message: error }] : []} />
				</Field.Field>
				<Field.Field>
					<Button type="submit" class="w-full" disabled={!canVerify}>
						{loading ? "Verifying…" : "Verify"}
					</Button>
					<Button
						type="button"
						variant="outline"
						class="w-full"
						onclick={onback}
						disabled={loading}
					>
						Use a different email
					</Button>
					<Field.Description class="text-center">
						Didn't receive the code?
						<button
							type="button"
							class="underline underline-offset-4 hover:text-primary"
							onclick={handleResend}
							disabled={resending || loading}
						>
							{resending ? "Resending…" : "Resend"}
						</button>
					</Field.Description>
				</Field.Field>
			</Field.Group>
		</form>
	</Card.Content>
</Card.Root>
