import {
	type AuthError,
	isAuthApiError,
	isAuthSessionMissingError,
} from "@supabase/supabase-js";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { readStoredSession } from "$lib/auth/storage";
import { showAuthWindow, showOverlayWindow } from "$lib/auth/window";
import { supabase } from "$lib/supabase";

/** How long an email OTP code remains valid for after being sent. */
export const OTP_EXPIRY_SECONDS = 5 * 60;

/** Tauri window label of the auth window (`tauri.conf.json`). */
const AUTH_WINDOW_LABEL = "auth";

export async function sendEmailOtp(email: string) {
	const { error } = await supabase.auth.signInWithOtp({
		email,
		options: {
			shouldCreateUser: true,
		},
	});
	if (error) throw error;
}

/**
 * Throws `WindowSwitchError` when the code was accepted (the user is signed
 * in) but the overlay could not be opened.
 */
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
 * Decides whether the overlay may show. Looks only at the keychain, so it
 * answers at once: no request is made, even when the device is offline or
 * the access token has expired. Without a stored session it opens the auth
 * window and resolves to false. Never rejects.
 *
 * The stored session is then confirmed with the Auth server in the
 * background (`confirmSession`).
 */
export async function ensureSignedIn(): Promise<boolean> {
	const stored = await readStoredSession().catch((error: unknown) => {
		// An unreadable keychain entry counts as signed out. Signing in
		// again writes a fresh one.
		console.error("[auth]", error);
		return null;
	});
	if (!stored) {
		await showAuthWindow().catch(logSwitchFailure);
		return false;
	}

	void confirmSession();
	return true;
}

/**
 * Confirms the stored session with the Auth server via `getUser()`.
 *
 * Only a definitive answer from the Auth server (session or user no longer
 * valid) clears local state and goes to the auth window. Anything else —
 * offline, server unreachable, rate limit, server error, an unreadable
 * reply — leaves the overlay open and the refresh token in place. auth-js
 * keeps retrying the refresh, and a refresh the server rejects arrives as
 * `SIGNED_OUT` (see `startAuthListener`).
 */
async function confirmSession(): Promise<void> {
	try {
		const { data, error } = await supabase.auth.getUser();
		const rejected = error ? isSessionRejectedError(error) : !data.user;
		if (!rejected) return;

		await clearLocalSession();
		await showAuthWindow().catch(logSwitchFailure);
	} catch (error) {
		// Not an answer about the session, e.g. the keychain could not be read.
		console.error("[auth]", error);
	}
}

/**
 * True when the Auth server itself said the session or user is no longer
 * valid: no session, or a 401 / 403 / 404 reply. These are the same replies
 * auth-js treats as "already signed out".
 */
function isSessionRejectedError(error: AuthError): boolean {
	if (isAuthSessionMissingError(error)) return true;
	return isAuthApiError(error) && [401, 403, 404].includes(error.status);
}

/** If already signed in, open the overlay (used on the auth window). */
export async function redirectIfAuthenticated() {
	const { data, error } = await supabase.auth.getUser();
	if (error || !data.user) return;
	await showOverlayWindow().catch(logSwitchFailure);
}

/**
 * Keeps window state in sync with Auth. Register once near app startup.
 * Returns an unsubscribe function.
 *
 * Both windows go to auth on sign-out or refresh failure. The auth window
 * also goes to the overlay whenever a session becomes available without
 * the user signing in again, such as a stored session that could only be
 * refreshed once the network came back.
 */
export function startAuthListener(): () => void {
	const onAuthWindow = getCurrentWebviewWindow().label === AUTH_WINDOW_LABEL;

	const {
		data: { subscription },
	} = supabase.auth.onAuthStateChange((event, session) => {
		if (event === "SIGNED_OUT") {
			void showAuthWindow().catch(logSwitchFailure);
			return;
		}
		if (
			onAuthWindow &&
			session &&
			(event === "SIGNED_IN" || event === "TOKEN_REFRESHED")
		) {
			void showOverlayWindow().catch(logSwitchFailure);
		}
	});

	return () => subscription.unsubscribe();
}

/** For callers that have nowhere to show a failed window switch. */
function logSwitchFailure(error: unknown) {
	console.error("[auth]", error);
}

async function clearLocalSession() {
	try {
		await supabase.auth.signOut({ scope: "local" });
	} catch {
		// Keychain may already be empty or unreachable; continue to auth UI.
	}
}
