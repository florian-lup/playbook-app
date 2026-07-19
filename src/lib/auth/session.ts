import type { Session } from "@supabase/supabase-js";
import { showAuthWindow, showOverlayWindow } from "$lib/auth/windows";
import { supabase } from "$lib/supabase";

/** How long an email OTP code remains valid for after being sent. */
export const OTP_EXPIRY_SECONDS = 5 * 60;

export async function sendEmailOtp(email: string) {
	const { error } = await supabase.auth.signInWithOtp({
		email,
		options: {
			shouldCreateUser: true,
		},
	});
	if (error) throw error;
}

export async function verifyEmailOtp(email: string, token: string) {
	const { data, error } = await supabase.auth.verifyOtp({
		email,
		token,
		type: "email",
	});
	if (error) throw error;
	if (!data.session)
		throw new Error("No session returned after OTP verification");
	await showOverlayWindow();
	return data.session;
}

export async function signOut() {
	const { error } = await supabase.auth.signOut();
	if (error) throw error;
	// Window switch is handled by startAuthListener on SIGNED_OUT.
}

/**
 * Confirms the stored session with the Auth server via `getUser()`.
 * On failure, clears local state and switches to the auth window.
 */
export async function ensureValidSession(): Promise<Session | null> {
	const { data, error } = await supabase.auth.getUser();
	if (error || !data.user) {
		await clearLocalSession();
		await showAuthWindow();
		return null;
	}

	const {
		data: { session },
	} = await supabase.auth.getSession();
	if (!session) {
		await clearLocalSession();
		await showAuthWindow();
		return null;
	}

	return session;
}

/** If already signed in, open the overlay (used on the auth window). */
export async function redirectIfAuthenticated() {
	const { data, error } = await supabase.auth.getUser();
	if (error || !data.user) return;
	await showOverlayWindow();
}

/**
 * Keeps window state in sync with Auth. Register once near app startup.
 * Returns an unsubscribe function.
 *
 * Page mounts own INITIAL_SESSION handling (`ensureValidSession` /
 * `redirectIfAuthenticated`) so this only reacts to live sign-out /
 * refresh failure.
 */
export function startAuthListener(): () => void {
	const {
		data: { subscription },
	} = supabase.auth.onAuthStateChange((event) => {
		if (event === "SIGNED_OUT") {
			void showAuthWindow();
		}
	});

	return () => subscription.unsubscribe();
}

async function clearLocalSession() {
	try {
		await supabase.auth.signOut({ scope: "local" });
	} catch {
		// Keychain may already be empty or unreachable; continue to auth UI.
	}
}
