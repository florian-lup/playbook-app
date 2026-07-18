<script lang="ts">
	import { openUrl } from "@tauri-apps/plugin-opener";
	import { Button } from "$lib/components/ui/button/index.js";
	import * as Card from "$lib/components/ui/card/index.js";
	import { Input } from "$lib/components/ui/input/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import { errorMessage } from "$lib/auth/errors";
	import { sendEmailOtp } from "$lib/auth/session";

	const TERMS_URL = "https://playbook.app/terms";
	const PRIVACY_URL = "https://playbook.app/privacy";

	let { onsent }: { onsent: (email: string) => void } = $props();

	const id = $props.id();

	function openExternal(event: MouseEvent, url: string) {
		event.preventDefault();
		void openUrl(url);
	}

	let email = $state("");
	let loading = $state(false);
	let error = $state<string | null>(null);

	async function handleSendCode(event: Event) {
		event.preventDefault();
		loading = true;
		error = null;
		try {
			await sendEmailOtp(email);
			onsent(email);
		} catch (e) {
			error = errorMessage(e, "Failed to send code");
		} finally {
			loading = false;
		}
	}
</script>

<Card.Root class="w-full max-w-sm bg-background/85 backdrop-blur-sm">
	<Card.Header>
		<Card.Title class="text-2xl">Playbook</Card.Title>
		<Card.Description>Enter your email to continue</Card.Description>
	</Card.Header>
	<Card.Content>
		<form onsubmit={handleSendCode}>
			<Field.Group>
				<Field.Field>
					<Field.Label for="email-{id}">Email</Field.Label>
					<Input
						id="email-{id}"
						type="email"
						placeholder="m@example.com"
						bind:value={email}
						autocomplete="email"
						required
						disabled={loading}
					/>
					<Field.Error errors={error ? [{ message: error }] : []} />
				</Field.Field>
				<Field.Field>
					<Button type="submit" class="w-full" disabled={loading}>
						{loading ? "Sending…" : "Continue"}
					</Button>
					<Field.Description class="text-center">
						By clicking continue, you agree to our
						<a href={TERMS_URL} onclick={(e) => openExternal(e, TERMS_URL)}
							>Terms of Service</a
						>
						and
						<a
							href={PRIVACY_URL}
							onclick={(e) => openExternal(e, PRIVACY_URL)}>Privacy Policy</a
						>.
					</Field.Description>
				</Field.Field>
			</Field.Group>
		</form>
	</Card.Content>
</Card.Root>
