import type { Session, SupportedStorage } from "@supabase/supabase-js";
import { invoke } from "@tauri-apps/api/core";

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

/** Persist Supabase Auth sessions in the OS keychain via Tauri commands. */
export const keychainStorage: SupportedStorage = {
	async getItem(_key) {
		const session = await invoke<Session | null>("get_session");
		return session ? JSON.stringify(session) : null;
	},

	async setItem(_key, value) {
		const parsed: unknown = JSON.parse(value);
		if (!isSession(parsed)) {
			throw new Error("keychain storage received a non-session payload");
		}
		await invoke("save_session", { session: parsed });
	},

	async removeItem(_key) {
		await invoke("clear_session");
	},
};
