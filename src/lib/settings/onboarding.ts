import { loadStoreValue, saveStoreValue } from "$lib/settings/persistence";

const ONBOARDING_COMPLETED_KEY = "onboardingCompleted";

/** Whether the first-run help dialog has been dismissed. Missing key → false. */
export async function loadOnboardingCompleted(): Promise<boolean> {
	return loadStoreValue(ONBOARDING_COMPLETED_KEY, false, (v) =>
		typeof v === "boolean" ? v : null,
	);
}

/** Persist that the user has seen/dismissed the help dialog. */
export async function markOnboardingCompleted(): Promise<void> {
	await saveStoreValue(ONBOARDING_COMPLETED_KEY, true);
}
