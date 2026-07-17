import { showAuthWindow, showOverlayWindow } from "$lib/auth/windows";
import { supabase } from "$lib/supabase";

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
	await showAuthWindow();
}
