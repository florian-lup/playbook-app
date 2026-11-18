import { supabase } from "$lib/supabase";

/** How many conversations each history page loads. */
const HISTORY_PAGE_SIZE = 5;

/** How many messages each transcript page loads (about five exchanges). */
const MESSAGES_PAGE_SIZE = 10;

const TITLE_MAX_LENGTH = 80;

export type ConversationSummary = {
	id: string;
	title: string;
	updatedAt: string;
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
};

type MessageRow = {
	id: string;
	role: string;
	content: string;
	created_at: string;
};

/** Single-line title taken from the first user message. */
export function conversationTitle(content: string): string {
	const singleLine = content.replace(/\s+/g, " ").trim();
	if (singleLine.length <= TITLE_MAX_LENGTH) return singleLine;
	return `${singleLine.slice(0, TITLE_MAX_LENGTH - 1)}…`;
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
		.select("id, title, updated_at")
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

export async function createConversation(input: {
	id: string;
	title: string;
}): Promise<void> {
	const userId = await requireUserId();
	const { error } = await supabase.from("conversations").insert({
		id: input.id,
		user_id: userId,
		title: input.title,
	});
	if (error) throw error;
}

export async function insertMessage(
	conversationId: string,
	message: StoredMessage,
): Promise<void> {
	const { error } = await supabase.from("messages").insert({
		id: message.id,
		conversation_id: conversationId,
		role: message.role,
		content: message.content,
	});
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

async function requireUserId(): Promise<string> {
	const {
		data: { session },
	} = await supabase.auth.getSession();
	const userId = session?.user.id;
	if (!userId) throw new Error("Not signed in");
	return userId;
}
