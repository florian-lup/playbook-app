import { supabase } from "$lib/supabase";

/** Local Playbook API. Override at build time with `PUBLIC_PLAYBOOK_API_URL`. */
const DEFAULT_API_URL = "http://127.0.0.1:8000";

/** Sonar search depth. The API also accepts `"pro"`. */
const SEARCH_MODE = "fast";

/** Refresh the access token this long before it expires. */
const TOKEN_REFRESH_LEEWAY_MS = 60_000;

/**
 * Newest messages included in one `POST /api/search` request.
 * The transcript can hold more. Earlier pages stay on screen, and this
 * cap does not grow when they are loaded.
 */
export const SEARCH_HISTORY_LIMIT = 30;

export type SearchMessage = {
	role: "user" | "assistant";
	content: string;
};

/** A search the API refused or could not finish. `message` is safe to show. */
export class SearchRequestError extends Error {
	constructor(message: string) {
		super(message);
		this.name = "SearchRequestError";
	}
}

/**
 * Streams one answer from `POST /api/search`.
 * The Playbook API checks the Supabase access token and sends the
 * conversation to Perplexity. Each `content_delta` is passed to `onDelta`.
 * Resolves when the answer is finished. Throws `SearchRequestError` when the
 * request fails, or `AbortError` when `signal` is aborted.
 */
export async function streamSearch(input: {
	messages: SearchMessage[];
	signal: AbortSignal;
	onDelta: (text: string) => void;
}): Promise<void> {
	await streamSearchOnce(input, false);
}

async function streamSearchOnce(
	input: {
		messages: SearchMessage[];
		signal: AbortSignal;
		onDelta: (text: string) => void;
	},
	retried: boolean,
): Promise<void> {
	const response = await fetch(`${apiBase()}/api/search`, {
		method: "POST",
		headers: {
			Authorization: `Bearer ${await accessToken()}`,
			Accept: "text/event-stream",
			"Content-Type": "application/json",
		},
		body: JSON.stringify({
			messages: input.messages,
			search: SEARCH_MODE,
		}),
		signal: input.signal,
		cache: "no-store",
	});

	if (response.status === 401 && !retried) {
		const refreshed = await supabase.auth.refreshSession();
		if (refreshed.error || !refreshed.data.session) {
			throw new SearchRequestError("Your session expired. Sign in again.");
		}
		return streamSearchOnce(input, true);
	}

	if (!response.ok) {
		throw new SearchRequestError(messageForStatus(response.status));
	}
	if (!response.body) {
		throw new SearchRequestError("Couldn't get a reply");
	}

	const reader = response.body.getReader();
	const decoder = new TextDecoder();
	let buffer = "";
	try {
		while (true) {
			const { done, value } = await reader.read();
			if (done) break;
			buffer += decoder.decode(value, { stream: true });
			const drained = consumeEvents(buffer, input.onDelta);
			buffer = drained.rest;
			if (drained.done) return;
		}
		buffer += decoder.decode();
		if (buffer.trim()) consumeEvents(`${buffer}\n\n`, input.onDelta);
	} finally {
		reader.releaseLock();
	}
}

function apiBase(): string {
	const configured = import.meta.env.PUBLIC_PLAYBOOK_API_URL;
	if (typeof configured === "string" && configured.trim()) {
		return configured.replace(/\/$/, "");
	}
	return DEFAULT_API_URL;
}

async function accessToken(): Promise<string> {
	const { data, error } = await supabase.auth.getSession();
	if (error || !data.session) {
		throw new SearchRequestError("You need to be signed in.");
	}

	const expiresAtMs = (data.session.expires_at ?? 0) * 1000;
	if (expiresAtMs - Date.now() > TOKEN_REFRESH_LEEWAY_MS) {
		return data.session.access_token;
	}

	const refreshed = await supabase.auth.refreshSession();
	if (refreshed.error || !refreshed.data.session) {
		throw new SearchRequestError("Your session expired. Sign in again.");
	}
	return refreshed.data.session.access_token;
}

function messageForStatus(status: number): string {
	if (status === 401) return "Your session expired. Sign in again.";
	if (status === 403) return "You need to be signed in.";
	if (status === 429) return "Too many messages. Wait a moment and try again.";
	if (status === 503) return "The assistant is unavailable right now.";
	return "Couldn't get a reply";
}

/** Pulls complete SSE events out of `buffer` and returns the remainder. */
function consumeEvents(
	buffer: string,
	onDelta: (text: string) => void,
): { rest: string; done: boolean } {
	const parts = buffer.split(/\r?\n\r?\n/);
	const rest = parts.pop() ?? "";
	for (const part of parts) {
		const data = eventData(part);
		if (!data) continue;
		let event: { type?: unknown; content?: unknown };
		try {
			event = JSON.parse(data) as { type?: unknown; content?: unknown };
		} catch {
			throw new SearchRequestError("Couldn't get a reply");
		}
		if (event.type === "content_delta" && typeof event.content === "string") {
			if (event.content) onDelta(event.content);
			continue;
		}
		if (event.type === "error") {
			throw new SearchRequestError("Couldn't get a reply");
		}
		if (event.type === "done") return { rest, done: true };
	}
	return { rest, done: false };
}

function eventData(raw: string): string {
	const lines = raw.split(/\r?\n/);
	const data: string[] = [];
	for (const line of lines) {
		if (!line.startsWith("data:")) continue;
		data.push(line.slice(5).trimStart());
	}
	return data.join("\n");
}
