<script lang="ts">
	import ArrowUpIcon from "@lucide/svelte/icons/arrow-up";
	import * as InputGroup from "$lib/components/ui/input-group/index.js";
	// Longest message the input accepts. To change it, see
	// MESSAGE LENGTH LIMITS in `persistence.ts`.
	import { MESSAGE_MAX_LENGTH } from "./persistence";

	let {
		value = $bindable(""),
		hasMessages = false,
		busy = false,
		onsend,
	}: {
		/** The text being typed. Bindable so the owner can hand text back. */
		value?: string;
		hasMessages?: boolean;
		/** A reply is still streaming, so another message waits. */
		busy?: boolean;
		onsend?: (message: string) => boolean | void;
	} = $props();

	const canSend = $derived(value.trim().length > 0 && !busy);
	const placeholder = $derived(hasMessages ? "Follow up…" : "Ask anything…");

	function send() {
		const trimmed = value.trim();
		if (!trimmed) return;
		if (onsend?.(trimmed) === false) return;
		// Blur before clearing so disabling the submit button does not
		// move focus into the textarea.
		if (document.activeElement instanceof HTMLElement) {
			document.activeElement.blur();
		}
		value = "";
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === "Enter" && !event.shiftKey) {
			event.preventDefault();
			send();
		}
	}
</script>

<form
	class="w-full"
	onsubmit={(event) => {
		event.preventDefault();
		send();
	}}
>
	<InputGroup.Root class="items-end">
		<InputGroup.Textarea
			{placeholder}
			aria-label="Message"
			autocomplete="off"
			rows={1}
			maxlength={MESSAGE_MAX_LENGTH}
			class="min-h-8 max-h-[4.75rem] overflow-y-auto text-sm [scrollbar-width:none] [-ms-overflow-style:none] [&::-webkit-scrollbar]:hidden"
			bind:value
			onkeydown={handleKeydown}
		/>
		<InputGroup.Addon align="inline-end" class="cursor-default">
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
</form>
