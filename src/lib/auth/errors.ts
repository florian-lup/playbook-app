import {
	isAuthApiError,
	isAuthRetryableFetchError,
} from "@supabase/supabase-js";

/** Shown when a request got no usable answer: offline, timed out, gateway error. */
const UNREACHABLE_MESSAGE =
	"Can't reach the server. Check your connection and try again.";

/**
 * User-facing auth error text.
 * Only messages written by the Supabase Auth API are shown as they are.
 * A request that got no answer shows one fixed message. Everything else —
 * Rust, keychain, unreadable replies, internal failures — uses `fallback`,
 * so consumers never see technical strings.
 */
export function errorMessage(error: unknown, fallback: string): string {
	if (isAuthApiError(error) && error.message.length > 0) {
		return error.message;
	}

	if (error !== undefined && error !== null) {
		console.error("[auth]", error);
	}

	return isAuthRetryableFetchError(error) ? UNREACHABLE_MESSAGE : fallback;
}
