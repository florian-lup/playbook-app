import { createClient } from "@supabase/supabase-js";
import { keychainStorage } from "$lib/auth/storage";

/** Public Supabase project config — safe to commit (publishable key). */
const supabaseUrl = "https://umuhfuaoxcmjcmrseimb.supabase.co";
const supabasePublishableKey = "sb_publishable_YmCeeZA1BeMHzl83KDQP5Q_skGA7l2q";

export const supabase = createClient(supabaseUrl, supabasePublishableKey, {
	auth: {
		storage: keychainStorage,
		persistSession: true,
		autoRefreshToken: true,
		detectSessionInUrl: false,
	},
});
