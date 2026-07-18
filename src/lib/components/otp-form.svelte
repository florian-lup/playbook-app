<script lang="ts">
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Card from "$lib/components/ui/card/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import * as InputOTP from "$lib/components/ui/input-otp/index.js";
	import { cn } from "$lib/utils.js";
	import { errorMessage } from "$lib/auth/errors";
	import {
		OTP_EXPIRY_SECONDS,
		sendEmailOtp,
		verifyEmailOtp,
	} from "$lib/auth/session";
	import type { ComponentProps } from "svelte";

	let {
		email,
		expiresAt = $bindable(),
		onback,
		class: className,
		...restProps
	}: {
		email: string;
		expiresAt: number;
		onback: () => void;
	} & ComponentProps<typeof Card.Root> = $props();

	const id = $props.id();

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

	async function handleResend(event: MouseEvent) {
		event.preventDefault();
		if (resending) return;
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

<Card.Root
	class={cn("w-full max-w-sm bg-background/70 ring-0", className)}
	{...restProps}
>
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
						maxlength={6}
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
						Enter the 6-digit code sent to your email.
					</Field.Description>
					<Field.Error errors={error ? [{ message: error }] : []} />
				</Field.Field>
				<Field.Field>
					<Button type="submit" class="w-full" disabled={loading}>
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
							disabled={resending}
						>
							{resending ? "Resending…" : "Resend"}
						</button>
					</Field.Description>
				</Field.Field>
			</Field.Group>
		</form>
	</Card.Content>
</Card.Root>
