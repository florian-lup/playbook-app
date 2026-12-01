import { SvelteSet } from "svelte/reactivity";
import { type DetectedGame, getDetectedGame } from "$lib/game";
import { getSoundEffects } from "$lib/settings/system";
import {
	ASSISTANT_MESSAGE_MAX_LENGTH,
	type ConversationCursor,
	type ConversationPage,
	type ConversationSummary,
	conversationTitle,
	deleteConversation,
	insertMessage,
	isMissingConversationError,
	listConversations,
	listMessages,
	MESSAGE_MAX_LENGTH,
	type MessageCursor,
	type StoredMessage,
	startConversation,
	toSafeText,
} from "./persistence";
import {
	SEARCH_HISTORY_LIMIT,
	type SearchMessage,
	SearchRequestError,
	streamSearch,
} from "./search";

export type ChatMessage = StoredMessage;

export type { ConversationSummary };

/** How many recently left transcripts stay in memory. */
const TRANSCRIPT_CACHE_SIZE = 5;

/** How long quitting waits for queued saves before giving up. */
const FLUSH_TIMEOUT_MS = 2000;

/** How long a new chat waits to learn the running game before saving without one. */
const GAME_DETECTION_TIMEOUT_MS = 1500;

/** A transcript kept in memory after the user left it, so reopening is instant. */
type KeptTranscript = {
	messages: ChatMessage[];
	hasEarlier: boolean;
	cursor: MessageCursor | null;
};

/** One in-flight reply. Aborting it must not save a reply the user abandoned. */
type SearchRun = {
	controller: AbortController;
	assistantId: string;
	/** The user left this chat, or threw the question away. */
	dropped: boolean;
};

/**
 * Overlay chat conversation state.
 * Messages are stored in Supabase (`conversations` / `messages`).
 * Answers come from the Playbook API search (`search.ts`). Keep that I/O in this
 * class rather than growing `overlay/+page.svelte`.
 * Assistant text is Markdown. While `streamingMessageId` points at a
 * message, append to that message's `content` and clear the id when the
 * reply is finished so the transcript can close unfinished Markdown.
 *
 * This app is the only writer of a user's chats, so what is in memory is
 * never out of date and nothing is fetched twice.
 *
 * History is one keyset page at a time, and the first page is loaded once
 * per app run. Local creates stay in the list until a fetch actually
 * returns them, and deletes stay hidden if a fetch was already in flight.
 *
 * A transcript opens on its newest page of messages. Earlier pages are
 * added above on request. The last few transcripts the user left are kept
 * in memory, so going back to one needs no request.
 *
 * User messages are shown at once. A reply streams in from the API, then
 * is saved the same way. One chat's messages stay strictly in order. A
 * message that cannot be saved stays in the transcript, marked in
 * `failedIds`, until the user retries or discards it.
 */
export class Chat {
	messages = $state<ChatMessage[]>([]);
	conversations = $state<ConversationSummary[]>([]);
	conversationId = $state<string | null>(null);
	error = $state<string | null>(null);
	/**
	 * Text in the message input. Kept here so a message that can no longer
	 * be sent anywhere can be handed back to the user.
	 */
	draft = $state("");
	/** Messages whose save failed. They wait for Retry or Discard. */
	readonly failedIds = new SvelteSet<string>();
	/**
	 * Assistant message still receiving tokens.
	 * Set this to that message's id while appending to its `content`, then
	 * clear it when the reply is finished.
	 */
	streamingMessageId = $state<string | null>(null);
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

	/**
	 * The game running when a chat was started, for chats not saved yet.
	 * Read once, at the first send, so a retry stores the same game.
	 */
	#startGames = new Map<string, Promise<DetectedGame | null>>();

	/** Rows the server has accepted, or that a fetch has returned. */
	#persistedIds = new Set<string>();

	/** Chats whose creation was sent at least once, whatever the outcome. */
	#attemptedIds = new Set<string>();

	/** Deleted, or found to be gone. In-flight fetches must not put them back. */
	#removedIds = new Set<string>();

	/**
	 * Messages accepted locally that a `listMessages` might not return yet:
	 * saved after that fetch started, still being saved, or failed.
	 * Dropped once a fetch returns them, or when discarded.
	 */
	#unseenMessages = new Map<string, ChatMessage[]>();

	/**
	 * Per chat, the local messages the server has not accepted yet, oldest
	 * first. Saving always takes the first one, so a chat's messages reach
	 * the server in the order they were written, retries included.
	 */
	#outbox = new Map<string, ChatMessage[]>();

	/** The reply currently streaming, per chat. */
	#searchRequests = new Map<string, SearchRun>();

	/**
	 * Chats whose last reply failed before any text arrived. Retry asks again
	 * without sending the question a second time.
	 */
	#searchFailed = new SvelteSet<string>();

	/** Replies already handed to the save queue. A second finish must not save twice. */
	#committedReplies = new Set<string>();

	/** Transcripts the user left, most recently left last. */
	#transcripts = new Map<string, KeptTranscript>();

	/** Bumped whenever the shown transcript is swapped, so a stale load cannot land. */
	#viewGeneration = 0;

	/** Latest send per chat. A reply from an older send is not written. */
	#replyEpoch = new Map<string, number>();

	/**
	 * Serializes writes so a conversation row exists before its messages,
	 * and so a delete runs after an in-flight save for the same chat.
	 */
	#saveChain: Promise<void> = Promise.resolve();

	hasMessages = $derived(this.messages.length > 0);

	/** Already a blank draft — New chat would not change anything. */
	isBlank = $derived(
		this.conversationId === null && this.messages.length === 0,
	);

	/** A reply is streaming in the open chat, so another send waits. */
	replying = $derived(
		this.streamingMessageId !== null &&
			this.messages.some((message) => message.id === this.streamingMessageId),
	);

	/** The open chat's last reply failed and can be asked for again. */
	canRetrySearch = $derived(
		this.conversationId !== null && this.#searchFailed.has(this.conversationId),
	);

	/**
	 * Loads the first history page once. After that it keeps the list as it
	 * is and only clears an error left over from an earlier action.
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
		if (this.#removedIds.has(id)) return;
		if (id === this.conversationId && !this.messagesLoading) return;

		this.#leaveView();
		this.#viewGeneration += 1;
		const generation = this.#viewGeneration;
		this.error = null;
		this.conversationId = id;
		this.#resetEarlierMessages();

		const kept = this.#transcripts.get(id);
		if (kept) {
			this.#transcripts.delete(id);
			this.messages = this.#withLocal(id, kept.messages);
			this.hasEarlierMessages = kept.hasEarlier;
			this.#messagesCursor = kept.cursor;
			this.messagesLoading = false;
			return;
		}

		this.messages = [];
		this.messagesLoading = true;
		try {
			const page = await listMessages(id);
			if (generation !== this.#viewGeneration || this.#removedIds.has(id)) {
				return;
			}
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

		// Swapping the transcript resets the flags below, so a page that lands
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
		const removed = this.conversations.find(
			(conversation) => conversation.id === id,
		);
		const wasActive = this.conversationId === id;
		this.historyError = null;
		this.#forgetLocal(id);
		this.#forgetConversation(id);
		if (wasActive) {
			this.#viewGeneration += 1;
			this.#resetView();
		}

		try {
			await this.#enqueue(async () => {
				// A chat that was never sent to the server has nothing to delete.
				if (!this.#persistedIds.has(id) && !this.#attemptedIds.has(id)) return;
				await deleteConversation(id);
			});
		} catch (error) {
			if (!this.#persistedIds.has(id)) {
				// Best effort only: as far as we know the chat never reached the
				// server, so there is nothing to put back.
				console.error("[chat]", error);
				return;
			}
			this.#removedIds.delete(id);
			if (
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
		this.#leaveView();
		this.#viewGeneration += 1;
		this.#resetView();
	};

	setError = (message: string): void => {
		this.error = message;
	};

	/**
	 * Returns false when a conversation switch is still loading or the text
	 * is over the length limit, so the input can keep the draft instead of
	 * dropping it.
	 *
	 * Unsent messages already in this chat are retried first, so the new
	 * one never reaches the server ahead of them.
	 */
	send = (content: string): boolean => {
		if (this.messagesLoading) return false;
		// One reply at a time. A follow-up queued now would be saved ahead of
		// the reply that is still streaming.
		if (this.conversationId && this.#searchRequests.has(this.conversationId)) {
			return false;
		}

		const text = toSafeText(content);
		// The input box already stops typing at the limit. This catches text
		// that got there another way, such as a message handed back to the
		// input. See MESSAGE LENGTH LIMITS in `persistence.ts`.
		if (text.length > MESSAGE_MAX_LENGTH) {
			this.error = `That message is too long. The limit is ${MESSAGE_MAX_LENGTH.toLocaleString("en-US")} characters.`;
			return false;
		}

		const creating = this.conversationId === null;
		const conversationId = this.conversationId ?? crypto.randomUUID();
		const generation = (this.#replyEpoch.get(conversationId) ?? 0) + 1;
		this.#replyEpoch.set(conversationId, generation);

		if (creating) {
			this.#pendingHistoryIds.add(conversationId);
			this.conversationId = conversationId;
			this.conversations = [
				{
					id: conversationId,
					title: conversationTitle(text),
					updatedAt: new Date().toISOString(),
					gameName: null,
				},
				...this.conversations,
			];
			this.#detectStartGame(conversationId);
		} else {
			this.#touchConversation(conversationId);
		}

		const userMessage: ChatMessage = {
			id: crypto.randomUUID(),
			role: "user",
			content: text,
		};
		this.#remember(conversationId, userMessage);
		this.messages.push(userMessage);
		this.error = null;
		this.#queue(conversationId, userMessage);
		this.#ask(conversationId, generation);

		return true;
	};

	/**
	 * Tries again to save every unsent message in the open chat, oldest first.
	 * When the last search never arrived, runs it again.
	 */
	retry = (): void => {
		const id = this.conversationId;
		if (!id) return;
		this.error = null;
		this.#flushSoon(id);
		if (!this.#searchFailed.has(id) || this.#searchRequests.has(id)) return;
		this.#ask(id, this.#replyEpoch.get(id) ?? 0);
	};

	/** Throws away one unsent message of the open chat. */
	discard = (messageId: string): void => {
		const id = this.conversationId;
		if (!id || !this.failedIds.has(messageId)) return;

		// A reply still in flight, or queued behind this message, answers
		// something the user is throwing away.
		this.#stopSearch(id);
		const outbox = this.#outbox.get(id) ?? [];
		const index = outbox.findIndex((message) => message.id === messageId);
		const trailing =
			index === -1
				? []
				: outbox
						.slice(index + 1)
						.filter((message) => message.role === "assistant");

		this.failedIds.delete(messageId);
		this.#removeFromOutbox(id, messageId);
		this.#forgetUnseen(id, messageId);
		this.#dropMessage(messageId);
		for (const message of trailing) {
			this.failedIds.delete(message.id);
			this.#committedReplies.delete(message.id);
			this.#removeFromOutbox(id, message.id);
			this.#forgetUnseen(id, message.id);
			this.#dropMessage(message.id);
		}
		this.#dropUncommitted(id);

		const unsent = this.#outbox.get(id) ?? [];
		if (unsent.length === 0) this.error = null;
		if (this.#persistedIds.has(id)) return;

		if (unsent.length === 0) {
			// The chat was never saved and has nothing left to send.
			void this.remove(id);
			return;
		}
		// The next unsent message is the one that will start the chat.
		this.#retitle(id, conversationTitle(unsent[0].content));
	};

	/**
	 * Resolves once every save and delete queued so far has finished, or
	 * after `timeoutMs`. Call before the app quits or the user signs out.
	 */
	flush = async (timeoutMs = FLUSH_TIMEOUT_MS): Promise<void> => {
		let timer: ReturnType<typeof setTimeout> | undefined;
		const timeout = new Promise<void>((resolve) => {
			timer = setTimeout(resolve, timeoutMs);
		});
		try {
			await Promise.race([this.#saveChain, timeout]);
		} finally {
			clearTimeout(timer);
		}
	};

	#setHistory(page: ConversationPage, mode: "replace" | "append"): void {
		for (const conversation of page.conversations) {
			this.#pendingHistoryIds.delete(conversation.id);
			this.#persistedIds.add(conversation.id);
		}
		const incoming = page.conversations.filter(
			(conversation) => !this.#removedIds.has(conversation.id),
		);

		if (mode === "replace") {
			const remoteIds = new Set(
				page.conversations.map((conversation) => conversation.id),
			);
			const pending = this.conversations.filter(
				(conversation) =>
					this.#pendingHistoryIds.has(conversation.id) &&
					!remoteIds.has(conversation.id) &&
					!this.#removedIds.has(conversation.id),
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

	/** Adds a message to its chat's outbox and starts saving. */
	#queue(conversationId: string, message: ChatMessage): void {
		const outbox = this.#outbox.get(conversationId);
		if (outbox) outbox.push(message);
		else this.#outbox.set(conversationId, [message]);
		this.#flushSoon(conversationId);
	}

	/** Gives every unsent message of a chat a fresh attempt. */
	#flushSoon(conversationId: string): void {
		for (const message of this.#outbox.get(conversationId) ?? []) {
			this.failedIds.delete(message.id);
		}
		void this.#enqueue(() => this.#flush(conversationId)).catch((error) => {
			console.error("[chat]", error);
		});
	}

	/**
	 * Saves a chat's outbox from the front until it is empty or a save
	 * fails. Runs on the save chain, so only one flush is active at a time.
	 */
	async #flush(conversationId: string): Promise<void> {
		while (true) {
			if (this.#removedIds.has(conversationId)) return;
			const message = this.#outbox.get(conversationId)?.[0];
			// Nothing left, or the front one is waiting for Retry or Discard.
			if (!message || this.failedIds.has(message.id)) return;

			try {
				if (this.#persistedIds.has(conversationId)) {
					await insertMessage(conversationId, message);
				} else {
					// Only a user message can be first: replies follow a saved one.
					const title = conversationTitle(message.content);
					const game = (await this.#startGames.get(conversationId)) ?? null;
					// The chat can be deleted while the game is being read.
					if (this.#removedIds.has(conversationId)) return;
					this.#attemptedIds.add(conversationId);
					await startConversation({
						id: conversationId,
						title,
						message,
						game,
					});
					this.#persistedIds.add(conversationId);
					this.#startGames.delete(conversationId);
					this.#retitle(conversationId, title);
				}
			} catch (error) {
				this.#saveFailed(conversationId, error);
				return;
			}

			this.#removeFromOutbox(conversationId, message.id);
		}
	}

	/**
	 * Marks everything still unsent in the chat as failed: the message that
	 * was refused, and the ones queued behind it that must not overtake it.
	 */
	#saveFailed(conversationId: string, error: unknown): void {
		const unsent = this.#outbox.get(conversationId) ?? [];
		if (
			this.#persistedIds.has(conversationId) &&
			isMissingConversationError(error)
		) {
			console.error("[chat]", error);
			this.#conversationGone(conversationId, unsent);
			return;
		}

		for (const message of unsent) this.failedIds.add(message.id);
		if (this.conversationId !== conversationId) {
			console.error("[chat]", error);
			return;
		}
		this.error = reportChatError(
			error,
			unsent[0]?.role === "assistant"
				? "Couldn't save the reply"
				: "Couldn't save your message",
		);
	}

	/**
	 * The server no longer has this chat (deleted elsewhere). Drops it
	 * locally and hands the unsent text back to the input.
	 */
	#conversationGone(conversationId: string, unsent: ChatMessage[]): void {
		const text = unsent
			.filter((message) => message.role === "user")
			.map((message) => message.content)
			.join("\n");
		const wasActive = this.conversationId === conversationId;

		this.#removedIds.add(conversationId);
		this.#forgetLocal(conversationId);
		this.#forgetConversation(conversationId);
		if (wasActive) {
			this.#viewGeneration += 1;
			this.#resetView();
		}
		if (text) this.draft = this.draft ? `${text}\n${this.draft}` : text;
		if (wasActive || text) {
			this.error = text
				? "That chat no longer exists. Your message is back in the input."
				: "That chat no longer exists.";
		}
	}

	/** Runs a search and streams the answer into the transcript. */
	#ask(conversationId: string, generation: number): void {
		if (this.#removedIds.has(conversationId)) return;
		if (this.#searchRequests.has(conversationId)) return;
		this.#searchFailed.delete(conversationId);

		const history = this.#searchHistory();
		if (history.length === 0) return;

		const assistant: ChatMessage = {
			id: crypto.randomUUID(),
			role: "assistant",
			content: "",
		};
		const run: SearchRun = {
			controller: new AbortController(),
			assistantId: assistant.id,
			dropped: false,
		};
		this.#searchRequests.set(conversationId, run);
		this.#remember(conversationId, assistant);
		if (this.#showMessage(conversationId, assistant)) {
			this.streamingMessageId = assistant.id;
		}

		void this.#runSearch(conversationId, generation, history, run);
	}

	async #runSearch(
		conversationId: string,
		generation: number,
		history: SearchMessage[],
		run: SearchRun,
	): Promise<void> {
		let content = "";
		try {
			await streamSearch({
				messages: history,
				signal: run.controller.signal,
				onDelta: (delta) => {
					if (run.dropped || this.#removedIds.has(conversationId)) return;
					if (this.#replyEpoch.get(conversationId) !== generation) return;
					const room = ASSISTANT_MESSAGE_MAX_LENGTH - content.length;
					if (room <= 0) return;
					content += delta.slice(0, room);
					this.#setMessageContent(conversationId, run.assistantId, content);
				},
			});
		} catch (error) {
			if (
				run.dropped ||
				this.#removedIds.has(conversationId) ||
				isAbortError(error)
			) {
				this.#dropAssistant(conversationId, run.assistantId);
				this.#clearRun(conversationId, run);
				return;
			}
			console.error("[chat]", error);
			if (content.trim()) {
				this.#commitReply(
					conversationId,
					run.assistantId,
					content,
					generation,
					run,
				);
				if (this.conversationId === conversationId) {
					this.error = "The reply was cut off.";
				}
				return;
			}
			this.#searchFailed.add(conversationId);
			this.#dropAssistant(conversationId, run.assistantId);
			this.#clearRun(conversationId, run);
			if (this.conversationId === conversationId) {
				this.error =
					error instanceof SearchRequestError
						? error.message
						: "Couldn't get a reply";
			}
			return;
		}

		if (run.dropped || this.#removedIds.has(conversationId)) {
			this.#dropAssistant(conversationId, run.assistantId);
			this.#clearRun(conversationId, run);
			return;
		}
		if (this.#replyEpoch.get(conversationId) !== generation) {
			if (content.trim()) {
				this.#commitReply(
					conversationId,
					run.assistantId,
					content,
					generation,
					run,
				);
			} else {
				this.#dropAssistant(conversationId, run.assistantId);
				this.#clearRun(conversationId, run);
			}
			return;
		}
		if (!content.trim()) {
			this.#searchFailed.add(conversationId);
			this.#dropAssistant(conversationId, run.assistantId);
			this.#clearRun(conversationId, run);
			if (this.conversationId === conversationId) {
				this.error = "Couldn't get a reply";
			}
			return;
		}
		this.#commitReply(
			conversationId,
			run.assistantId,
			content,
			generation,
			run,
		);
	}

	/** Saves a finished reply and, when it is on screen, plays the chat cue. */
	#commitReply(
		conversationId: string,
		assistantId: string,
		content: string,
		generation: number,
		run: SearchRun,
	): void {
		if (this.streamingMessageId === assistantId) this.streamingMessageId = null;
		this.#clearRun(conversationId, run);
		if (this.#removedIds.has(conversationId)) return;
		if (this.#committedReplies.has(assistantId)) return;

		const text = toSafeText(content);
		this.#committedReplies.add(assistantId);
		this.#setMessageContent(conversationId, assistantId, text);
		this.#touchConversation(conversationId);
		if (
			this.conversationId === conversationId &&
			this.#replyEpoch.get(conversationId) === generation &&
			getSoundEffects()
		) {
			const audio = new Audio("/success-chime.mp3");
			void audio.play().catch(() => {});
		}
		this.#queue(conversationId, {
			id: assistantId,
			role: "assistant",
			content: text,
		});
	}

	/** Stops the reply in flight. A reply that already finished stays saved. */
	#stopSearch(conversationId: string): void {
		const run = this.#searchRequests.get(conversationId);
		if (!run) return;
		run.dropped = true;
		run.controller.abort();
		this.#searchRequests.delete(conversationId);
		this.#searchFailed.delete(conversationId);
	}

	#clearRun(conversationId: string, run: SearchRun): void {
		if (this.#searchRequests.get(conversationId) === run) {
			this.#searchRequests.delete(conversationId);
		}
	}

	/** Newest loaded messages the model should see, without an empty reply. */
	#searchHistory(): SearchMessage[] {
		const history: SearchMessage[] = [];
		for (const message of this.messages) {
			if (message.role !== "user" && message.role !== "assistant") continue;
			if (!message.content.trim()) continue;
			history.push({ role: message.role, content: message.content });
		}
		if (history.length <= SEARCH_HISTORY_LIMIT) return history;
		return history.slice(-SEARCH_HISTORY_LIMIT);
	}

	#setMessageContent(
		conversationId: string,
		messageId: string,
		content: string,
	): void {
		const live = this.messages.find((message) => message.id === messageId);
		if (live) live.content = content;

		const stored = this.#unseenMessages
			.get(conversationId)
			?.find((message) => message.id === messageId);
		if (stored && stored !== live) stored.content = content;

		const cached = this.#transcripts
			.get(conversationId)
			?.messages.find((message) => message.id === messageId);
		if (cached && cached !== live && cached !== stored)
			cached.content = content;
	}

	#dropAssistant(conversationId: string, messageId: string): void {
		if (this.streamingMessageId === messageId) this.streamingMessageId = null;
		this.#forgetUnseen(conversationId, messageId);
		const kept = this.#transcripts.get(conversationId);
		if (kept) {
			kept.messages = kept.messages.filter(
				(message) => message.id !== messageId,
			);
		}
		if (this.conversationId === conversationId) this.#dropMessage(messageId);
	}

	/** Removes a reply that is on screen but has not been queued for saving. */
	#dropUncommitted(conversationId: string): void {
		const outbox = new Set(
			(this.#outbox.get(conversationId) ?? []).map((message) => message.id),
		);
		const unseen = this.#unseenMessages.get(conversationId) ?? [];
		for (const message of [...unseen]) {
			if (message.role !== "assistant") continue;
			if (this.#committedReplies.has(message.id) || outbox.has(message.id)) {
				continue;
			}
			this.#dropAssistant(conversationId, message.id);
		}
	}

	/**
	 * Reads the running game for a chat that is being started, and shows it
	 * on the chat's history row. Best effort: no game, detection switched
	 * off, or a failed or slow read all mean the chat is saved without one.
	 */
	#detectStartGame(conversationId: string): void {
		// Saving waits for this, so it must settle whatever the scan does.
		const detection = Promise.race([
			getDetectedGame().catch(() => null),
			new Promise<null>((resolve) => {
				setTimeout(() => resolve(null), GAME_DETECTION_TIMEOUT_MS);
			}),
		]);
		this.#startGames.set(conversationId, detection);
		void detection.then((game) => {
			if (!game || this.#removedIds.has(conversationId)) return;
			const conversation = this.conversations.find(
				(item) => item.id === conversationId,
			);
			if (conversation) conversation.gameName = game.name;
		});
	}

	/** Keeps the open transcript in memory before the view moves on. */
	#leaveView(): void {
		const id = this.conversationId;
		if (!id || this.messagesLoading || this.#removedIds.has(id)) return;

		this.#transcripts.delete(id);
		this.#transcripts.set(id, {
			messages: $state.snapshot(this.messages),
			hasEarlier: this.hasEarlierMessages,
			cursor: this.#messagesCursor,
		});
		if (this.#transcripts.size > TRANSCRIPT_CACHE_SIZE) {
			const oldest = this.#transcripts.keys().next().value;
			if (oldest !== undefined) this.#transcripts.delete(oldest);
		}
	}

	/** Back to a blank draft. */
	#resetView(): void {
		this.conversationId = null;
		this.messages = [];
		this.#resetEarlierMessages();
		this.messagesLoading = false;
		this.error = null;
	}

	/** Drops everything kept in memory for a chat that is going away. */
	#forgetLocal(id: string): void {
		this.#stopSearch(id);
		for (const message of this.#outbox.get(id) ?? []) {
			this.failedIds.delete(message.id);
		}
		this.#outbox.delete(id);
		this.#unseenMessages.delete(id);
		this.#pendingHistoryIds.delete(id);
		this.#startGames.delete(id);
		this.#transcripts.delete(id);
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
		if (this.#removedIds.has(id)) return;
		const current = this.conversations.find(
			(conversation) => conversation.id === id,
		);
		if (!current) return;
		this.conversations = [
			{ ...current, updatedAt: new Date().toISOString() },
			...this.conversations.filter((conversation) => conversation.id !== id),
		];
	}

	#retitle(id: string, title: string): void {
		const conversation = this.conversations.find((item) => item.id === id);
		if (conversation && conversation.title !== title) {
			conversation.title = title;
		}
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

	#removeFromOutbox(conversationId: string, messageId: string): void {
		const outbox = this.#outbox.get(conversationId);
		if (!outbox) return;
		const next = outbox.filter((message) => message.id !== messageId);
		if (next.length === 0) this.#outbox.delete(conversationId);
		else this.#outbox.set(conversationId, next);
	}

	#resetEarlierMessages(): void {
		this.hasEarlierMessages = false;
		this.messagesLoadingEarlier = false;
		this.#messagesCursor = null;
	}

	/**
	 * A transcript from memory plus the local messages that arrived for it
	 * while it was not on screen, such as a reply that landed after the
	 * user left. Those are always newer than everything kept.
	 */
	#withLocal(conversationId: string, kept: ChatMessage[]): ChatMessage[] {
		const unseen = this.#unseenMessages.get(conversationId);
		if (!unseen?.length) return kept;

		const shown = new Set(kept.map((message) => message.id));
		const missing = unseen.filter((message) => !shown.has(message.id));
		return missing.length === 0 ? kept : [...kept, ...missing];
	}

	/**
	 * Server rows plus the local messages that fetch could not include:
	 * saved after it started, still being saved, or failed.
	 *
	 * A chat's messages are saved in the order they were written, and unsent
	 * ones are always the newest. So everything up to the newest local
	 * message this fetch returned is already stored: either in the rows or
	 * earlier than them. Only what came after can be missing.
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

function isAbortError(error: unknown): boolean {
	return error instanceof Error && error.name === "AbortError";
}
