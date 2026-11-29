import { createClient } from "@supabase/supabase-js";
import { keychainStorage, SESSION_STORAGE_KEY } from "$lib/auth/storage";

/** Public Supabase project config — safe to commit (publishable key). */
const supabaseUrl = "https://umuhfuaoxcmjcmrseimb.supabase.co";
const supabasePublishableKey = "sb_publishable_YmCeeZA1BeMHzl83KDQP5Q_skGA7l2q";

/**
 * A database request that stalls is aborted after this long, so one hung
 * call cannot hold up everything queued behind it.
 */
const DATABASE_TIMEOUT_MS = 15_000;

/**
 * An Auth request that stalls is aborted after this long. auth-js treats
 * that like any other network failure, so a hung connection cannot hold up
 * sign-in, a token refresh, or the database calls waiting for that token.
 */
const AUTH_TIMEOUT_MS = 15_000;

const authUrlPrefix = `${supabaseUrl}/auth/v1/`;

/** `fetch` with `AUTH_TIMEOUT_MS` applied to Auth requests only. */
const fetchWithAuthTimeout: typeof fetch = (input, init) => {
	const url = input instanceof Request ? input.url : String(input);
	if (!url.startsWith(authUrlPrefix)) return fetch(input, init);

	const timeout = AbortSignal.timeout(AUTH_TIMEOUT_MS);
	const signal = init?.signal
		? AbortSignal.any([init.signal, timeout])
		: timeout;
	return fetch(input, { ...init, signal });
};

export const supabase = createClient(supabaseUrl, supabasePublishableKey, {
	global: { fetch: fetchWithAuthTimeout },
	db: { timeout: DATABASE_TIMEOUT_MS },
	auth: {
		storage: keychainStorage,
		storageKey: SESSION_STORAGE_KEY,
		persistSession: true,
		autoRefreshToken: true,
		detectSessionInUrl: false,
	},
});
