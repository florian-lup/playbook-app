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
	type MessageCursor,
	type StoredMessage,
} from "./persistence";

export type ChatMessage = StoredMessage;

export type { ConversationSummary };

/**
 * Overlay chat conversation state.
 * Messages are stored in Supabase (`conversations` / `messages`).
 * Stub assistant replies live here until the real coach is wired up —
 * keep coach I/O in this class rather than growing `overlay/+page.svelte`.
 *
 * History is one keyset page at a time, then kept for the session.
 * Local creates stay in the list until a fetch actually returns them,
 * and deletes stay hidden if a fetch was already in flight.
 *
 * A transcript opens on its newest page of messages. Earlier pages are
 * added above on request.
 */
export class Chat {
	messages = $state<ChatMessage[]>([]);
	conversations = $state<ConversationSummary[]>([]);
	conversationId = $state<string | null>(null);
	error = $state<string | null>(null);
	/** True while a selected conversation's messages are loading. */
	messagesLoading = $state(false);
	/** True while an earlier page of the open chat's messages is loading. */
	messagesLoadingEarlier = $state(false);
	/** Whether the open chat has earlier messages that are not loaded yet. */
	hasEarlierMessages = $state(false);
	/** True while the first history page is loading. */
	historyLoading = $state(false);
	/** True while an older history page is loading. */
	historyLoadingMore = $state(false);
	/** Whether another page of older chats is available. */
	hasMoreHistory = $state(false);
	/** The first history page has been loaded for this session. */
	historyLoaded = $state(false);
	/** Shown in the history dialog when a history fetch or delete fails. */
	historyError = $state<string | null>(null);

	/** Last server row already loaded. The next page starts after this. */
	#historyCursor: ConversationCursor | null = null;

	/** Oldest server message loaded for the open chat. The earlier page ends before this. */
	#messagesCursor: MessageCursor | null = null;

	/** Conversations created locally that no fetch has returned yet. */
	#pendingHistoryIds = new Set<string>();

	/** Rows the server has accepted, or that a fetch has returned. */
	#persistedIds = new Set<string>();

	/** User deleted these. In-flight fetches must not put them back. */
	#removedIds = new Set<string>();

	/** Create failed. Later saves and fetches must not revive the row. */
	#discardedIds = new Set<string>();

	/**
	 * Messages accepted locally whose insert a later `listMessages`
	 * might have missed. Dropped once a fetch returns them, or on failure.
	 */
	#unseenMessages = new Map<string, ChatMessage[]>();

	/** Bumped on `open` and `newChat` so a stale transcript cannot land. */
	#viewGeneration = 0;

	/** Latest send per chat. An older stub for that same chat is not stored. */
	#replyEpoch = new Map<string, number>();

	/**
	 * Serializes writes so a conversation row exists before its messages,
	 * and so a delete runs after an in-flight create for the same chat.
	 */
	#saveChain: Promise<void> = Promise.resolve();

	hasMessages = $derived(this.messages.length > 0);

	/** Already a blank draft — New chat would not change anything. */
	isBlank = $derived(
		this.conversationId === null && this.messages.length === 0,
	);

	/**
	 * Loads the first history page once. Later calls keep the list already
	 * in memory and only clear an error left over from an earlier action.
	 */
	refreshHistory = async (): Promise<void> => {
		if (this.historyLoading) return;
		if (this.historyLoaded) {
			this.historyError = null;
			return;
		}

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
		if (this.#isHidden(id)) return;
		if (id === this.conversationId && !this.messagesLoading) return;

		this.#viewGeneration += 1;
		const generation = this.#viewGeneration;
		this.error = null;
		this.conversationId = id;
		this.messages = [];
		this.#resetEarlierMessages();
		this.messagesLoading = true;
		try {
			const page = await listMessages(id);
			if (generation !== this.#viewGeneration || this.#isHidden(id)) return;
			this.messages = this.#mergeUnseen(id, page.messages);
			this.hasEarlierMessages = page.hasMore;
			this.#messagesCursor = page.cursor;
		} catch (error) {
			if (generation !== this.#viewGeneration) return;
			// Back to a blank draft: the chat can be picked again, and a send
			// cannot land in a transcript that never loaded.
			this.conversationId = null;
			this.error = reportChatError(error, "Couldn't open that chat");
		} finally {
			if (generation === this.#viewGeneration) this.messagesLoading = false;
		}
	};

	loadEarlierMessages = async (): Promise<void> => {
		const id = this.conversationId;
		const cursor = this.#messagesCursor;
		if (
			!id ||
			!cursor ||
			!this.hasEarlierMessages ||
			this.messagesLoadingEarlier ||
			this.messagesLoading
		) {
			return;
		}

		// `open` and `newChat` reset the flags below, so a page that lands
		// after the view changed must leave them alone.
		const generation = this.#viewGeneration;
		this.messagesLoadingEarlier = true;
		this.error = null;
		try {
			const page = await listMessages(id, cursor);
			if (generation !== this.#viewGeneration) return;
			const shown = new Set(this.messages.map((message) => message.id));
			const earlier = page.messages.filter((message) => !shown.has(message.id));
			this.messages = [...earlier, ...this.messages];
			this.hasEarlierMessages = page.hasMore;
			if (page.cursor) this.#messagesCursor = page.cursor;
		} catch (error) {
			if (generation !== this.#viewGeneration) return;
			this.error = reportChatError(error, "Couldn't load earlier messages");
		} finally {
			if (generation === this.#viewGeneration) {
				this.messagesLoadingEarlier = false;
			}
		}
	};

	remove = async (id: string): Promise<void> => {
		if (this.#removedIds.has(id)) return;

		this.#removedIds.add(id);
		this.#pendingHistoryIds.delete(id);
		this.#unseenMessages.delete(id);
		const removed = this.conversations.find(
			(conversation) => conversation.id === id,
		);
		const wasActive = this.conversationId === id;
		this.historyError = null;
		this.#forgetConversation(id);
		if (wasActive) this.newChat();

		try {
			await this.#enqueue(() => deleteConversation(id));
		} catch (error) {
			this.#removedIds.delete(id);
			if (
				this.#persistedIds.has(id) &&
				removed &&
				!this.conversations.some((conversation) => conversation.id === id)
			) {
				this.conversations = [...this.conversations, removed].sort(
					compareConversationsNewestFirst,
				);
			}
			this.historyError = reportChatError(error, "Couldn't delete that chat");
		}
	};

	newChat = (): void => {
		this.#viewGeneration += 1;
		this.conversationId = null;
		this.messages = [];
		this.#resetEarlierMessages();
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

		const creating = this.conversationId === null;
		const conversationId = this.conversationId ?? crypto.randomUUID();
		const generation = (this.#replyEpoch.get(conversationId) ?? 0) + 1;
		this.#replyEpoch.set(conversationId, generation);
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
		this.#remember(conversationId, userMessage);
		this.messages.push(userMessage);
		this.error = null;

		const persisted = this.#enqueue(async () => {
			if (this.#isHidden(conversationId)) {
				this.#forgetUnseen(conversationId, userMessage.id);
				return;
			}
			try {
				if (creating) {
					await createConversation({ id: conversationId, title });
					this.#persistedIds.add(conversationId);
				}
				if (this.#isHidden(conversationId)) {
					this.#forgetUnseen(conversationId, userMessage.id);
					return;
				}
				await insertMessage(conversationId, {
					id: userMessage.id,
					role: userMessage.role,
					content: userMessage.content,
				});
			} catch (error) {
				if (creating) this.#discardedIds.add(conversationId);
				this.#forgetUnseen(conversationId, userMessage.id);
				throw error;
			}
		});

		void persisted.catch((error) => {
			const deletedByUser = this.#removedIds.has(conversationId);
			const stillHere = this.conversationId === conversationId;
			if (creating) {
				this.#forgetConversation(conversationId);
				if (stillHere && !deletedByUser) {
					this.conversationId = null;
					this.messages = [];
					this.error = reportChatError(error, "Couldn't save your message");
				} else {
					console.error("[chat]", error);
				}
				if (!deletedByUser) {
					void deleteConversation(conversationId).catch((deleteError) => {
						console.error("[chat]", deleteError);
					});
				}
				return;
			}
			if (stillHere && !deletedByUser) {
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
		for (const conversation of page.conversations) {
			this.#pendingHistoryIds.delete(conversation.id);
			this.#persistedIds.add(conversation.id);
		}
		const incoming = page.conversations.filter(
			(conversation) => !this.#isHidden(conversation.id),
		);

		if (mode === "replace") {
			const remoteIds = new Set(
				page.conversations.map((conversation) => conversation.id),
			);
			const pending = this.conversations.filter(
				(conversation) =>
					this.#pendingHistoryIds.has(conversation.id) &&
					!remoteIds.has(conversation.id) &&
					!this.#isHidden(conversation.id),
			);
			this.conversations = [...pending, ...incoming].sort(
				compareConversationsNewestFirst,
			);
			this.#historyCursor = page.cursor;
		} else {
			const seen = new Set(
				this.conversations.map((conversation) => conversation.id),
			);
			const next = incoming.filter(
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
		// A newer send in this chat supersedes this stub. Leaving does not.
		if (this.#replyEpoch.get(conversationId) !== generation) return;
		if (this.#isHidden(conversationId)) return;

		const assistant: ChatMessage = {
			id: crypto.randomUUID(),
			role: "assistant",
			content: "Got it — I'll help with that once the coach is wired up.",
		};
		this.#remember(conversationId, assistant);
		const shown = this.#showMessage(conversationId, assistant);
		this.#touchConversation(conversationId);
		if (shown && getSoundEffects()) {
			const audio = new Audio("/success-chime.mp3");
			void audio.play().catch(() => {});
		}

		try {
			await this.#enqueue(async () => {
				if (this.#isHidden(conversationId)) {
					this.#forgetUnseen(conversationId, assistant.id);
					return;
				}
				await insertMessage(conversationId, {
					id: assistant.id,
					role: assistant.role,
					content: assistant.content,
				});
			});
		} catch (error) {
			this.#forgetUnseen(conversationId, assistant.id);
			if (this.conversationId === conversationId && !this.messagesLoading) {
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
		if (this.#isHidden(id)) return;
		const current = this.conversations.find(
			(conversation) => conversation.id === id,
		);
		if (!current) return;
		this.conversations = [
			{ ...current, updatedAt: new Date().toISOString() },
			...this.conversations.filter((conversation) => conversation.id !== id),
		];
	}

	#showMessage(conversationId: string, message: ChatMessage): boolean {
		if (this.conversationId !== conversationId || this.messagesLoading) {
			return false;
		}
		if (this.messages.some((item) => item.id === message.id)) return false;
		this.messages.push(message);
		return true;
	}

	#remember(conversationId: string, message: ChatMessage): void {
		const unseen = this.#unseenMessages.get(conversationId);
		if (!unseen) {
			this.#unseenMessages.set(conversationId, [message]);
			return;
		}
		if (!unseen.some((item) => item.id === message.id)) unseen.push(message);
	}

	#forgetUnseen(conversationId: string, messageId: string): void {
		const unseen = this.#unseenMessages.get(conversationId);
		if (!unseen) return;
		const next = unseen.filter((message) => message.id !== messageId);
		if (next.length === 0) this.#unseenMessages.delete(conversationId);
		else this.#unseenMessages.set(conversationId, next);
	}

	#resetEarlierMessages(): void {
		this.hasEarlierMessages = false;
		this.messagesLoadingEarlier = false;
		this.#messagesCursor = null;
	}

	/**
	 * The newest page of server rows plus local messages that fetch might
	 * have started too early to see.
	 *
	 * A chat's messages are saved in the order they were sent, so everything
	 * up to the newest one this page returned is already stored: either in
	 * the page or earlier than it. Only what came after can be missing.
	 */
	#mergeUnseen(conversationId: string, saved: ChatMessage[]): ChatMessage[] {
		const unseen = this.#unseenMessages.get(conversationId);
		if (!unseen?.length) return saved;

		const seen = new Set(saved.map((message) => message.id));
		const newestSaved = unseen.findLastIndex((message) => seen.has(message.id));
		const stillUnseen = unseen.slice(newestSaved + 1);
		if (stillUnseen.length === 0) this.#unseenMessages.delete(conversationId);
		else this.#unseenMessages.set(conversationId, stillUnseen);
		return stillUnseen.length === 0 ? saved : [...saved, ...stillUnseen];
	}

	#dropMessage(id: string): void {
		const index = this.messages.findIndex((message) => message.id === id);
		if (index !== -1) this.messages.splice(index, 1);
	}

	#isHidden(id: string): boolean {
		return this.#removedIds.has(id) || this.#discardedIds.has(id);
	}
}

function compareConversationsNewestFirst(
	a: ConversationSummary,
	b: ConversationSummary,
): number {
	const aTime = Date.parse(a.updatedAt);
	const bTime = Date.parse(b.updatedAt);
	const aValue = Number.isNaN(aTime) ? 0 : aTime;
	const bValue = Number.isNaN(bTime) ? 0 : bTime;
	if (aValue !== bValue) return aValue < bValue ? 1 : -1;
	if (a.id !== b.id) return a.id < b.id ? 1 : -1;
	return 0;
}

function reportChatError(error: unknown, fallback: string): string {
	console.error("[chat]", error);
	return fallback;
}
