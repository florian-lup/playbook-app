import type { Session, SupportedStorage } from "@supabase/supabase-js";
import { invoke } from "@tauri-apps/api/core";

/**
 * The storage key that holds the session. Set as `storageKey` on the
 * Supabase client so this module knows it without deriving it from the
 * project URL.
 */
export const SESSION_STORAGE_KEY = "playbook-session";

/**
 * auth-js also uses other keys for short-lived helper values (such as the
 * PKCE code verifier) and removes them freely, including whenever a
 * sign-in request fails. Those stay in memory. Only the session key reaches
 * the keychain, so removing a helper value can never delete the session.
 */
const helperItems = new Map<string, string>();

function isSession(value: unknown): value is Session {
	if (!value || typeof value !== "object") return false;
	const session = value as Record<string, unknown>;
	return (
		typeof session.access_token === "string" &&
		typeof session.refresh_token === "string" &&
		typeof session.token_type === "string" &&
		"user" in session
	);
}

/**
 * The session as it is in the keychain right now. Local only: unlike
 * `supabase.auth.getSession()` it never waits for a token refresh, so it
 * answers at once even offline. The access token may be expired.
 */
export function readStoredSession(): Promise<Session | null> {
	return invoke<Session | null>("get_session");
}

/** Persist Supabase Auth sessions in the OS keychain via Tauri commands. */
export const keychainStorage: SupportedStorage = {
	async getItem(key) {
		if (key !== SESSION_STORAGE_KEY) return helperItems.get(key) ?? null;
		const session = await readStoredSession();
		return session ? JSON.stringify(session) : null;
	},

	async setItem(key, value) {
		if (key !== SESSION_STORAGE_KEY) {
			helperItems.set(key, value);
			return;
		}
		const parsed: unknown = JSON.parse(value);
		if (!isSession(parsed)) {
			throw new Error("keychain storage received a non-session payload");
		}
		await invoke("save_session", { session: parsed });
	},

	async removeItem(key) {
		if (key !== SESSION_STORAGE_KEY) {
			helperItems.delete(key);
			return;
		}
		await invoke("clear_session");
	},
};
