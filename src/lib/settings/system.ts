import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import {
	getStore,
	loadStoreValue,
	saveStoreValue,
} from "$lib/settings/persistence";

/**
 * Defaults for system settings.
 * `alwaysOnTop` / `launchHidden` / `hardwareAcceleration` are paint placeholders
 * until Rust loaders resolve — keep those in sync with `DEFAULT_*` in
 * `overlay/prefs.rs` and `hardware_acceleration.rs`.
 * Native settings are read/written only via Rust commands (not the JS store).
 *
 * Model: missing store key → default; user change → persist override.
 */
export const DEFAULT_SYSTEM = {
	soundEffects: false,
	autoLaunch: true,
	alwaysOnTop: true,
	launchHidden: false,
	hardwareAcceleration: true,
};

/** Last loaded/saved value — sync reads for chat cues without prop-drilling. */
let soundEffectsCache = DEFAULT_SYSTEM.soundEffects;

/** Current sound-effects preference (populated by `loadSoundEffects` / `saveSoundEffects`). */
export function getSoundEffects(): boolean {
	return soundEffectsCache;
}

export async function loadSoundEffects(): Promise<boolean> {
	const value = await loadStoreValue(
		"soundEffects",
		DEFAULT_SYSTEM.soundEffects,
		(v) => (typeof v === "boolean" ? v : null),
	);
	soundEffectsCache = value;
	return value;
}

export async function saveSoundEffects(value: boolean): Promise<void> {
	await saveStoreValue("soundEffects", value);
	soundEffectsCache = value;
}

/**
 * OS registration is the source of truth after the first choice.
 * On first run (no stored preference), apply the default by enabling autostart.
 */
export async function loadAutoLaunch(): Promise<boolean> {
	try {
		const store = await getStore();
		const stored = await store.get<boolean>("autoLaunch");

		if (typeof stored !== "boolean") {
			try {
				await setAutoLaunch(DEFAULT_SYSTEM.autoLaunch);
				return DEFAULT_SYSTEM.autoLaunch;
			} catch {
				// OS registration failed — report the real state, not the intent,
				// so the toggle doesn't show enabled while autostart isn't registered.
				try {
					return await isEnabled();
				} catch {
					return false;
				}
			}
		}

		try {
			return await isEnabled();
		} catch {
			return stored;
		}
	} catch {
		return DEFAULT_SYSTEM.autoLaunch;
	}
}

export async function setAutoLaunch(value: boolean): Promise<void> {
	if (value) {
		await enable();
	} else {
		await disable();
	}

	const store = await getStore();
	await store.set("autoLaunch", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
async function loadRustBool(
	command: string,
	fallback: boolean,
): Promise<boolean> {
	try {
		return await invoke<boolean>(command);
	} catch {
		return fallback;
	}
}

async function setRustBool(command: string, value: boolean): Promise<void> {
	await invoke(command, { value });
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadAlwaysOnTop(): Promise<boolean> {
	return loadRustBool("get_always_on_top", DEFAULT_SYSTEM.alwaysOnTop);
}

/** Apply always-on-top to the current window without rewriting the store. */
export async function applyAlwaysOnTop(value: boolean): Promise<void> {
	await getCurrentWindow().setAlwaysOnTop(value);
}

/** Persist via Rust and apply to the overlay window. */
export async function setAlwaysOnTop(value: boolean): Promise<void> {
	await setRustBool("set_always_on_top", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadLaunchHidden(): Promise<boolean> {
	return loadRustBool("get_launch_hidden", DEFAULT_SYSTEM.launchHidden);
}

/** Persist via Rust — takes effect on the next cold launch of the overlay. */
export async function setLaunchHidden(value: boolean): Promise<void> {
	await setRustBool("set_launch_hidden", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadHardwareAcceleration(): Promise<boolean> {
	return loadRustBool(
		"get_hardware_acceleration",
		DEFAULT_SYSTEM.hardwareAcceleration,
	);
}

/** Persist via Rust — takes effect on the next app restart. */
export async function setHardwareAcceleration(value: boolean): Promise<void> {
	await setRustBool("set_hardware_acceleration", value);
}

/**
 * Value actually applied to the WebView at process startup — stays accurate
 * after the overlay window is recreated mid-session, unlike the stored value.
 */
export async function loadAppliedHardwareAcceleration(): Promise<boolean> {
	return loadRustBool(
		"get_applied_hardware_acceleration",
		DEFAULT_SYSTEM.hardwareAcceleration,
	);
}
