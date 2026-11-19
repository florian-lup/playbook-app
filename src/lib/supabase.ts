import { createClient } from "@supabase/supabase-js";
import { keychainStorage } from "$lib/auth/storage";

/** Public Supabase project config — safe to commit (publishable key). */
const supabaseUrl = "https://umuhfuaoxcmjcmrseimb.supabase.co";
const supabasePublishableKey = "sb_publishable_YmCeeZA1BeMHzl83KDQP5Q_skGA7l2q";

/**
 * A database request that stalls is aborted after this long, so one hung
 * call cannot hold up everything queued behind it.
 */
const DATABASE_TIMEOUT_MS = 15_000;

export const supabase = createClient(supabaseUrl, supabasePublishableKey, {
	db: { timeout: DATABASE_TIMEOUT_MS },
	auth: {
		storage: keychainStorage,
		persistSession: true,
		autoRefreshToken: true,
		detectSessionInUrl: false,
	},
});
