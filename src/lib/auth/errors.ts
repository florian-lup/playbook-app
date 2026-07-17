import { isAuthError } from "@supabase/supabase-js";

/**
 * User-facing auth error text.
 * Only Supabase Auth API messages are shown; Rust/keychain/internal
 * failures use `fallback` so consumers never see technical strings.
 */
export function errorMessage(error: unknown, fallback: string): string {
	if (isAuthError(error) && error.message.length > 0) {
		return error.message;
	}

	if (error !== undefined && error !== null) {
		console.error("[auth]", error);
	}

	return fallback;
}
