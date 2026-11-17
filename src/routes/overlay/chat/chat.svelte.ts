import { getSoundEffects } from "$lib/settings/system";
import {
	type ConversationCursor,
	type ConversationPage,
	type ConversationSummary,
	conversationTitle,
	createConversation,
	deleteConversation,
	insertMessage,
	listConversations,
	listMessages,
	type StoredMessage,
} from "./persistence";

export type ChatMessage = StoredMessage;

export type { ConversationSummary };

/**
 * Overlay chat conversation state.
 * Messages are stored in Supabase (`conversations` / `messages`).
 * Stub assistant replies live here until the real coach is wired up —
 * keep coach I/O in this class rather than growing `overlay/+page.svelte`.
 */
export class Chat {
	messages = $state<ChatMessage[]>([]);
	conversations = $state<ConversationSummary[]>([]);
	conversationId = $state<string | null>(null);
	error = $state<string | null>(null);
	/** True while a selected conversation's messages are loading. */
	messagesLoading = $state(false);
	/** True while the first history page is loading. */
	historyLoading = $state(false);
	/** True while an older history page is loading. */
	historyLoadingMore = $state(false);
	/** Whether another page of older chats is available. */
	hasMoreHistory = $state(false);
	/** The first history page has been loaded for this session. */
	historyLoaded = $state(false);
	/** Shown in the history dialog when a history fetch fails. */
	historyError = $state<string | null>(null);

	/** Last server row already loaded. The next page starts after this. */
	#historyCursor: ConversationCursor | null = null;

	/** Conversations created locally that may not be in a history page yet. */
	#pendingHistoryIds = new Set<string>();

	/** Bumped on `send`, `newChat`, and `open` so an older stub reply is ignored. */
	#replyGeneration = 0;

	/**
	 * Serializes writes so a conversation row exists before its messages,
	 * and so message order matches the order they were sent.
	 */
	#saveChain: Promise<void> = Promise.resolve();

	hasMessages = $derived(this.messages.length > 0);

	refreshHistory = async (): Promise<void> => {
		if (this.historyLoaded || this.historyLoading) return;

		this.historyLoading = true;
		this.historyError = null;
		try {
			this.#setHistory(await listConversations(), "replace");
			this.historyLoaded = true;
		} catch (error) {
			this.historyError = reportChatError(error, "Couldn't load chat history");
		} finally {
			this.historyLoading = false;
		}
	};

	loadMoreHistory = async (): Promise<void> => {
		if (
			!this.hasMoreHistory ||
			this.historyLoadingMore ||
			!this.#historyCursor
		) {
			return;
		}

		this.historyLoadingMore = true;
		this.historyError = null;
		try {
			this.#setHistory(await listConversations(this.#historyCursor), "append");
		} catch (error) {
			this.historyError = reportChatError(error, "Couldn't load more chats");
		} finally {
			this.historyLoadingMore = false;
		}
	};

	open = async (id: string): Promise<void> => {
		if (id === this.conversationId && !this.messagesLoading) return;

		this.#replyGeneration += 1;
		const generation = this.#replyGeneration;
		this.error = null;
		this.conversationId = id;
		this.messages = [];
		this.messagesLoading = true;
		try {
			const messages = await listMessages(id);
			if (generation !== this.#replyGeneration) return;
			this.messages = messages;
		} catch (error) {
			if (generation !== this.#replyGeneration) return;
			this.error = reportChatError(error, "Couldn't open that chat");
		} finally {
			if (generation === this.#replyGeneration) this.messagesLoading = false;
		}
	};

	remove = async (id: string): Promise<void> => {
		try {
			await deleteConversation(id);
			this.#forgetConversation(id);
			if (this.conversationId === id) this.newChat();
		} catch (error) {
			this.error = reportChatError(error, "Couldn't delete that chat");
		}
	};

	newChat = (): void => {
		this.#replyGeneration += 1;
		this.conversationId = null;
		this.messages = [];
		this.messagesLoading = false;
		this.error = null;
	};

	setError = (message: string): void => {
		this.error = message;
	};

	/**
	 * Returns false when a conversation switch is still loading, so the
	 * input can keep the draft instead of dropping it.
	 */
	send = (content: string): boolean => {
		if (this.messagesLoading) return false;

		this.#replyGeneration += 1;
		const generation = this.#replyGeneration;
		const creating = this.conversationId === null;
		const conversationId = this.conversationId ?? crypto.randomUUID();
		const title = conversationTitle(content);

		if (creating) {
			this.#pendingHistoryIds.add(conversationId);
			this.conversationId = conversationId;
			this.conversations = [
				{
					id: conversationId,
					title,
					updatedAt: new Date().toISOString(),
				},
				...this.conversations,
			];
		} else {
			this.#touchConversation(conversationId);
		}

		const userMessage: ChatMessage = {
			id: crypto.randomUUID(),
			role: "user",
			content,
		};
		this.messages.push(userMessage);
		this.error = null;

		const persisted = this.#enqueue(async () => {
			if (creating) {
				await createConversation({ id: conversationId, title });
				this.#pendingHistoryIds.delete(conversationId);
			}
			await insertMessage(conversationId, {
				id: userMessage.id,
				role: userMessage.role,
				content: userMessage.content,
			});
		});

		void persisted.catch((error) => {
			const stillHere = this.conversationId === conversationId;
			if (creating) {
				this.#forgetConversation(conversationId);
				if (stillHere) {
					this.conversationId = null;
					this.messages = [];
					this.error = reportChatError(error, "Couldn't save your message");
				} else {
					console.error("[chat]", error);
				}
				void deleteConversation(conversationId).catch((deleteError) => {
					console.error("[chat]", deleteError);
				});
				return;
			}
			if (stillHere) {
				this.#dropMessage(userMessage.id);
				this.error = reportChatError(error, "Couldn't save your message");
			} else {
				console.error("[chat]", error);
			}
		});

		setTimeout(() => {
			void this.#reply(generation, conversationId, persisted);
		}, 3000);

		return true;
	};

	#setHistory(page: ConversationPage, mode: "replace" | "append"): void {
		if (mode === "replace") {
			const remoteIds = new Set(
				page.conversations.map((conversation) => conversation.id),
			);
			const pending = this.conversations.filter(
				(conversation) =>
					this.#pendingHistoryIds.has(conversation.id) &&
					!remoteIds.has(conversation.id),
			);
			this.conversations = [...pending, ...page.conversations].sort(
				compareConversationsNewestFirst,
			);
			this.#historyCursor = page.cursor;
		} else {
			const seen = new Set(
				this.conversations.map((conversation) => conversation.id),
			);
			const next = page.conversations.filter(
				(conversation) => !seen.has(conversation.id),
			);
			this.conversations = [...this.conversations, ...next];
			if (page.cursor) this.#historyCursor = page.cursor;
		}
		this.hasMoreHistory = page.hasMore;
	}

	#enqueue(task: () => Promise<void>): Promise<void> {
		const run = this.#saveChain.then(task, task);
		this.#saveChain = run.then(
			() => undefined,
			() => undefined,
		);
		return run;
	}

	async #reply(
		generation: number,
		conversationId: string,
		persisted: Promise<void>,
	): Promise<void> {
		try {
			await persisted;
		} catch {
			return;
		}

		const stillViewing = () =>
			generation === this.#replyGeneration &&
			this.conversationId === conversationId;

		if (!stillViewing()) return;

		const assistant: ChatMessage = {
			id: crypto.randomUUID(),
			role: "assistant",
			content: "Got it — I'll help with that once the coach is wired up.",
		};
		this.messages.push(assistant);
		this.#touchConversation(conversationId);
		if (getSoundEffects()) {
			const audio = new Audio("/success-chime.mp3");
			void audio.play().catch(() => {});
		}

		try {
			await this.#enqueue(() =>
				insertMessage(conversationId, {
					id: assistant.id,
					role: assistant.role,
					content: assistant.content,
				}),
			);
		} catch (error) {
			if (stillViewing()) {
				this.#dropMessage(assistant.id);
				this.error = reportChatError(error, "Couldn't save the reply");
			} else {
				console.error("[chat]", error);
			}
		}
	}

	/**
	 * Drops a row from the loaded list. When that empties the list and older
	 * pages remain, loads the next page so those chats stay reachable.
	 */
	#forgetConversation(id: string): void {
		this.#pendingHistoryIds.delete(id);
		this.conversations = this.conversations.filter(
			(conversation) => conversation.id !== id,
		);
		if (this.conversations.length === 0) void this.loadMoreHistory();
	}

	#touchConversation(id: string): void {
		const current = this.conversations.find(
			(conversation) => conversation.id === id,
		);
		if (!current) return;
		this.conversations = [
			{ ...current, updatedAt: new Date().toISOString() },
			...this.conversations.filter((conversation) => conversation.id !== id),
		];
	}

	#dropMessage(id: string): void {
		const index = this.messages.findIndex((message) => message.id === id);
		if (index !== -1) this.messages.splice(index, 1);
	}
}

function compareConversationsNewestFirst(
	a: ConversationSummary,
	b: ConversationSummary,
): number {
	if (a.updatedAt !== b.updatedAt) return a.updatedAt < b.updatedAt ? 1 : -1;
	if (a.id !== b.id) return a.id < b.id ? 1 : -1;
	return 0;
}

function reportChatError(error: unknown, fallback: string): string {
	console.error("[chat]", error);
	return fallback;
}
