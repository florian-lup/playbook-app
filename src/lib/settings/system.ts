import { invoke } from "@tauri-apps/api/core";
import { loadStoreValue, saveStoreValue } from "$lib/settings/persistence";

/**
 * Defaults for system settings.
 * `autoLaunch` / `alwaysOnTop` / `launchHidden` / `gameDetection` are paint
 * placeholders until Rust loaders resolve — keep those in sync with
 * `DEFAULT_*` in `autostart.rs`, `overlay/prefs.rs` and `game/prefs.rs`.
 * Native settings are read/written only via Rust commands (not the JS store).
 *
 * Model: missing store key → default; user change → persist override.
 */
export const DEFAULT_SYSTEM = {
	soundEffects: false,
	autoLaunch: true,
	alwaysOnTop: true,
	launchHidden: false,
	gameDetection: true,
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

/**
 * Whether the OS starts the app at system startup. Rust applies the default
 * on first run; this reads the OS registration, not a stored copy.
 */
export async function loadAutoLaunch(): Promise<boolean> {
	return loadRustBool("get_auto_launch", DEFAULT_SYSTEM.autoLaunch);
}

/** Register or unregister with the OS via Rust, then persist the choice. */
export async function setAutoLaunch(value: boolean): Promise<void> {
	await setRustBool("set_auto_launch", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadAlwaysOnTop(): Promise<boolean> {
	return loadRustBool("get_always_on_top", DEFAULT_SYSTEM.alwaysOnTop);
}

/** Persist via Rust and apply to the overlay window. */
export async function setAlwaysOnTop(value: boolean): Promise<void> {
	await setRustBool("set_always_on_top", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadLaunchHidden(): Promise<boolean> {
	return loadRustBool("get_launch_hidden", DEFAULT_SYSTEM.launchHidden);
}

/** Persist via Rust — takes effect the next time the OS starts the app at system startup. */
export async function setLaunchHidden(value: boolean): Promise<void> {
	await setRustBool("set_launch_hidden", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadGameDetection(): Promise<boolean> {
	return loadRustBool("get_game_detection", DEFAULT_SYSTEM.gameDetection);
}

/** Persist via Rust — while off, Rust scans no processes and reports no game. */
export async function setGameDetection(value: boolean): Promise<void> {
	await setRustBool("set_game_detection", value);
}
