import { getSoundEffects } from "$lib/settings/system";

export type ChatMessage = {
	id: string;
	role: "user" | "assistant";
	content: string;
};

/**
 * Overlay chat conversation state.
 * Stub assistant replies live here until the real coach is wired up —
 * keep coach I/O in this class rather than growing `overlay/+page.svelte`.
 */
export class Chat {
	messages = $state<ChatMessage[]>([]);
	error = $state<string | null>(null);

	/** Bumped on `newChat` so in-flight stub replies are ignored. */
	#replyGeneration = 0;

	hasMessages = $derived(this.messages.length > 0);

	newChat = (): void => {
		this.#replyGeneration += 1;
		this.messages = [];
		this.error = null;
	};

	setError = (message: string): void => {
		this.error = message;
	};

	send = (content: string): void => {
		this.messages.push({
			id: crypto.randomUUID(),
			role: "user",
			content,
		});

		const generation = this.#replyGeneration;
		setTimeout(() => {
			if (generation !== this.#replyGeneration) return;

			this.messages.push({
				id: crypto.randomUUID(),
				role: "assistant",
				content: "Got it — I'll help with that once the coach is wired up.",
			});

			if (getSoundEffects()) {
				const audio = new Audio("/success-chime.mp3");
				void audio.play().catch(() => {});
			}
		}, 3000);
	};
}
