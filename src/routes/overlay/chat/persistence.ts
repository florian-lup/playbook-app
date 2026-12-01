import type { DetectedGame } from "$lib/game";
import { supabase } from "$lib/supabase";

/** How many conversations each history page loads. */
const HISTORY_PAGE_SIZE = 20;

/** How many messages each transcript page loads. */
const MESSAGES_PAGE_SIZE = 30;

/** Title length in characters. The database allows up to 120. */
const TITLE_MAX_LENGTH = 80;

/**
 * MESSAGE LENGTH LIMITS (per single message, not per conversation)
 *
 *   user messages:  4,000 characters  <- `MESSAGE_MAX_LENGTH` below
 *   AI replies:    32,000 characters  <- database only, nothing in the app
 *
 * The user limit is kept low on purpose: a message is sent again as context
 * on later turns. One request includes only the newest
 * `SEARCH_HISTORY_LIMIT` messages (`search.ts`), so a single message's length
 * is what that turn can cost. A conversation as a whole has no size limit.
 *
 * The limit is enforced in two places that must agree:
 *   1. Here. Used by the input box (`chat-input.svelte`, `maxlength`) and
 *      by `Chat.send` (`chat.svelte.ts`), which refuses longer text.
 *   2. The database: check constraint `messages_content_length` on
 *      `public.messages` (migration `message_length_limit_per_role`).
 *      It rejects anything longer, whatever client sent it.
 *
 * To change a limit, change the number here and run a migration like:
 *
 *   alter table public.messages drop constraint messages_content_length;
 *   alter table public.messages add constraint messages_content_length check (
 *     char_length(content) >= 1
 *     and char_length(content) <= case role when 'user' then 4000 else 32000 end
 *   );
 *
 * Raise the database first, then the app. If the app allows more than the
 * database, longer messages stay "Not sent" and Retry never succeeds.
 * The search stops a reply at `ASSISTANT_MESSAGE_MAX_LENGTH` so it can be
 * saved. Raise the database first, then this number.
 */
export const MESSAGE_MAX_LENGTH = 4_000;

/** Database limit for one assistant message (`messages_content_length`). */
export const ASSISTANT_MESSAGE_MAX_LENGTH = 32_000;

export type ConversationSummary = {
	id: string;
	title: string;
	updatedAt: string;
	/** Game that was running when the chat started, if one was detected. */
	gameName: string | null;
};

export type ConversationCursor = {
	updatedAt: string;
	id: string;
};

export type ConversationPage = {
	conversations: ConversationSummary[];
	hasMore: boolean;
	/** Last row of this page. The next page starts after this `(updatedAt, id)`. */
	cursor: ConversationCursor | null;
};

export type StoredMessage = {
	id: string;
	role: "user" | "assistant";
	content: string;
};

export type MessageCursor = {
	createdAt: string;
	id: string;
};

export type MessagePage = {
	/** Oldest first, ready to render. */
	messages: StoredMessage[];
	hasMore: boolean;
	/** Oldest row of this page. The earlier page ends before this `(createdAt, id)`. */
	cursor: MessageCursor | null;
};

type ConversationRow = {
	id: string;
	title: string | null;
	updated_at: string;
	game_name: string | null;
};

type MessageRow = {
	id: string;
	role: string;
	content: string;
	created_at: string;
};

/**
 * Single-line title taken from the first user message.
 * Cut by whole characters, never through the middle of an emoji: half an
 * emoji is not valid text and the database rejects it.
 */
export function conversationTitle(content: string): string {
	const singleLine = content.replace(/\s+/g, " ").trim();
	const characters = Array.from(singleLine);
	if (characters.length <= TITLE_MAX_LENGTH) return singleLine;
	return `${characters.slice(0, TITLE_MAX_LENGTH - 1).join("")}…`;
}

/**
 * Replaces stray halves of emoji (lone surrogates) that the database
 * would reject. Ordinary text comes back unchanged.
 */
export function toSafeText(content: string): string {
	return content.replace(/\p{Surrogate}/gu, "\uFFFD");
}

/**
 * True when a message was refused because its conversation is gone, for
 * example deleted from another device.
 */
export function isMissingConversationError(error: unknown): boolean {
	if (typeof error !== "object" || error === null) return false;
	const { code, message } = error as { code?: unknown; message?: unknown };
	if (code === "23503") return true;
	return (
		code === "42501" &&
		typeof message === "string" &&
		message.includes("row-level security")
	);
}

/**
 * One page of conversations, newest first.
 * `before` is the last row already shown. Ordering is `updated_at` desc, then
 * `id` desc, so rows that share a timestamp are not skipped.
 */
export async function listConversations(
	before?: ConversationCursor,
): Promise<ConversationPage> {
	let query = supabase
		.from("conversations")
		.select("id, title, updated_at, game_name")
		.order("updated_at", { ascending: false })
		.order("id", { ascending: false })
		.limit(HISTORY_PAGE_SIZE + 1);

	if (before) {
		query = query.or(olderThan("updated_at", before.updatedAt, before.id));
	}

	const { data, error } = await query;
	if (error) throw error;

	const rows = ((data ?? []) as ConversationRow[]).map((row) => ({
		id: row.id,
		title: row.title?.trim() || "Untitled chat",
		updatedAt: row.updated_at,
		gameName: row.game_name?.trim() || null,
	}));
	const hasMore = rows.length > HISTORY_PAGE_SIZE;
	const conversations = hasMore ? rows.slice(0, HISTORY_PAGE_SIZE) : rows;
	const oldest = conversations.at(-1);

	return {
		conversations,
		hasMore,
		cursor: oldest ? { updatedAt: oldest.updatedAt, id: oldest.id } : null,
	};
}

/**
 * One page of a conversation's messages, returned oldest first.
 * Without `before` this is the newest page. `before` is the oldest row
 * already shown, so the page holds the messages just before it.
 */
export async function listMessages(
	conversationId: string,
	before?: MessageCursor,
): Promise<MessagePage> {
	let query = supabase
		.from("messages")
		.select("id, role, content, created_at")
		.eq("conversation_id", conversationId)
		.order("created_at", { ascending: false })
		.order("id", { ascending: false })
		.limit(MESSAGES_PAGE_SIZE + 1);

	if (before) {
		query = query.or(olderThan("created_at", before.createdAt, before.id));
	}

	const { data, error } = await query;
	if (error) throw error;

	const rows = (data ?? []) as MessageRow[];
	const hasMore = rows.length > MESSAGES_PAGE_SIZE;
	const page = hasMore ? rows.slice(0, MESSAGES_PAGE_SIZE) : rows;
	const oldest = page.at(-1);

	const messages: StoredMessage[] = [];
	for (const row of page.toReversed()) {
		if (row.role !== "user" && row.role !== "assistant") continue;
		messages.push({
			id: row.id,
			role: row.role,
			content: row.content,
		});
	}

	return {
		messages,
		hasMore,
		cursor: oldest ? { createdAt: oldest.created_at, id: oldest.id } : null,
	};
}

/**
 * Creates a conversation together with its first user message, in one
 * request and one transaction, so a chat is never stored without a message.
 * Safe to repeat with the same ids: a second call changes nothing.
 *
 * `game` is the game running when the chat started. It is stored with the
 * conversation (id, name, version) and cannot be changed afterwards.
 */
export async function startConversation(input: {
	id: string;
	title: string;
	message: StoredMessage;
	game: DetectedGame | null;
}): Promise<void> {
	const { error } = await supabase.rpc("start_conversation", {
		p_id: input.id,
		p_title: input.title,
		p_message_id: input.message.id,
		p_content: input.message.content,
		p_game_id: input.game?.id ?? null,
		p_game_name: input.game?.name ?? null,
		p_game_version: input.game?.version ?? null,
	});
	if (error) throw error;
}

/**
 * Adds a message to an existing conversation.
 * Safe to repeat with the same id: a message that already landed is left
 * alone, so a retry after a timeout cannot store it twice.
 */
export async function insertMessage(
	conversationId: string,
	message: StoredMessage,
): Promise<void> {
	const { error } = await supabase.from("messages").upsert(
		{
			id: message.id,
			conversation_id: conversationId,
			role: message.role,
			content: message.content,
		},
		{ onConflict: "id", ignoreDuplicates: true },
	);
	if (error) throw error;
}

export async function deleteConversation(id: string): Promise<void> {
	const { error } = await supabase.from("conversations").delete().eq("id", id);
	if (error) throw error;
}

/**
 * PostgREST keyset filter: rows strictly after `(time, id)` when sorted by
 * `column` desc, then `id` desc.
 */
function olderThan(
	column: "updated_at" | "created_at",
	time: string,
	id: string,
): string {
	const quotedTime = quoteFilterValue(time);
	const quotedId = quoteFilterValue(id);
	return `${column}.lt.${quotedTime},and(${column}.eq.${quotedTime},id.lt.${quotedId})`;
}

function quoteFilterValue(value: string): string {
	if (!/^[0-9A-Za-z.:_+ -]+$/.test(value)) {
		throw new Error("Invalid history cursor");
	}
	return `"${value}"`;
}
