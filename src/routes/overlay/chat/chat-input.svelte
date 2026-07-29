<script lang="ts">
	import { onDestroy } from "svelte";
	import ArrowUpIcon from "@lucide/svelte/icons/arrow-up";
	import MicIcon from "@lucide/svelte/icons/mic";
	import * as InputGroup from "$lib/components/ui/input-group/index.js";
	import {
		createDictationSession,
		isSpeechRecognitionSupported,
		type DictationSession,
	} from "./speech-recognition";

	let {
		hasMessages = false,
		onsend,
	}: {
		hasMessages?: boolean;
		onsend?: (message: string) => void;
	} = $props();

	let message = $state("");
	let listening = $state(false);
	let dictationError = $state<string | null>(null);
	const canSend = $derived(message.trim().length > 0);
	const placeholder = $derived(hasMessages ? "Follow up…" : "Ask anything…");
	const speechSupported = isSpeechRecognitionSupported();

	let session: DictationSession | null = null;
	let sessionBase = "";

	function stopListening() {
		session?.stop();
		session = null;
		listening = false;
	}

	function startListening() {
		dictationError = null;
		const base = message.trim();
		sessionBase = base.length > 0 ? `${base} ` : "";

		session = createDictationSession({
			onTranscript: (transcript) => {
				message = `${sessionBase}${transcript}`;
			},
			onEnd: () => {
				session = null;
				listening = false;
			},
			onError: (error) => {
				session = null;
				listening = false;
				if (error === "no-speech" || error === "aborted") return;
				dictationError =
					error === "not-allowed"
						? "Microphone permission is required for dictation."
						: "Dictation failed. Try again.";
			},
		});

		if (!session) return;

		try {
			session.start();
			listening = true;
		} catch {
			session = null;
			listening = false;
			dictationError = "Dictation failed. Try again.";
		}
	}

	function toggleDictation() {
		if (listening) {
			stopListening();
			return;
		}
		startListening();
	}

	/** Called from the global dictation shortcut. */
	export function toggleDictationFromShortcut() {
		if (!speechSupported) {
			dictationError = "Dictation is not supported in this environment.";
			return;
		}
		toggleDictation();
	}

	function send() {
		const trimmed = message.trim();
		if (!trimmed) return;
		if (listening) stopListening();
		onsend?.(trimmed);
		// Blur before clearing so disabling the submit button does not
		// move focus into the textarea.
		if (document.activeElement instanceof HTMLElement) {
			document.activeElement.blur();
		}
		message = "";
		dictationError = null;
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === "Enter" && !event.shiftKey) {
			event.preventDefault();
			send();
		}
	}

	onDestroy(() => {
		stopListening();
	});
</script>

<form
	class="w-full"
	onsubmit={(event) => {
		event.preventDefault();
		send();
	}}
>
	<InputGroup.Root>
		<InputGroup.Textarea
			{placeholder}
			aria-label="Message"
			autocomplete="off"
			rows={1}
			class="min-h-8 max-h-[4.75rem] overflow-y-auto text-sm [scrollbar-width:none] [-ms-overflow-style:none] [&::-webkit-scrollbar]:hidden"
			bind:value={message}
			onkeydown={handleKeydown}
		/>
		<InputGroup.Addon align="block-end" class="cursor-default justify-end">
			{#if speechSupported}
				<InputGroup.Button
					type="button"
					variant={listening ? "destructive" : "ghost"}
					size="icon-xs"
					aria-label={listening ? "Stop dictation" : "Start dictation"}
					aria-pressed={listening}
					onclick={toggleDictation}
				>
					<MicIcon />
				</InputGroup.Button>
			{/if}
			<InputGroup.Button
				type="submit"
				variant="default"
				size="icon-xs"
				disabled={!canSend}
				aria-label="Send message"
			>
				<ArrowUpIcon />
			</InputGroup.Button>
		</InputGroup.Addon>
	</InputGroup.Root>
	{#if dictationError}
		<p class="mt-1 px-1 text-xs text-destructive">{dictationError}</p>
	{/if}
</form>
