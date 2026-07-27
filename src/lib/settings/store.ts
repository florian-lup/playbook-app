import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { load, type Store } from "@tauri-apps/plugin-store";

/**
 * Last resort if `get_native_settings_defaults` is unreachable.
 * Keep in sync with `DEFAULT_*` in `src-tauri/src/settings.rs`.
 */
const NATIVE_FALLBACK = {
	alwaysOnTop: true,
	launchHidden: false,
	overlayVisibilityShortcut: "Control+Space",
	overlayInteractiveShortcut: "Shift+Space",
} as const;

type NativeSettingsDefaults = {
	alwaysOnTop: boolean;
	launchHidden: boolean;
	overlayVisibilityShortcut: string;
	overlayInteractiveShortcut: string;
};

/**
 * Frontend-owned defaults (`soundEffects`, `autoLaunch`).
 * Always-on-top and overlay shortcut defaults live in Rust — use the loaders.
 */
export const DEFAULT_SETTINGS: {
	soundEffects: boolean;
	autoLaunch: boolean;
} = {
	soundEffects: false,
	autoLaunch: true,
};

let storePromise: Promise<Store> | null = null;
let nativeDefaultsPromise: Promise<NativeSettingsDefaults> | null = null;

function getStore(): Promise<Store> {
	if (!storePromise) {
		storePromise = load("settings.json", { autoSave: true }).catch(
			(error: unknown) => {
				storePromise = null;
				throw error;
			},
		);
	}
	return storePromise;
}

/** Cached Rust-owned defaults. Falls back to `NATIVE_FALLBACK` if invoke fails. */
async function getNativeSettingsDefaults(): Promise<NativeSettingsDefaults> {
	if (!nativeDefaultsPromise) {
		nativeDefaultsPromise = invoke<NativeSettingsDefaults>(
			"get_native_settings_defaults",
		).catch(() => {
			nativeDefaultsPromise = null;
			return { ...NATIVE_FALLBACK };
		});
	}
	return nativeDefaultsPromise;
}

export async function loadSoundEffects(): Promise<boolean> {
	try {
		const store = await getStore();
		const value = await store.get<boolean>("soundEffects");
		return typeof value === "boolean" ? value : DEFAULT_SETTINGS.soundEffects;
	} catch {
		return DEFAULT_SETTINGS.soundEffects;
	}
}

export async function saveSoundEffects(value: boolean): Promise<void> {
	const store = await getStore();
	await store.set("soundEffects", value);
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
				await setAutoLaunch(DEFAULT_SETTINGS.autoLaunch);
				return DEFAULT_SETTINGS.autoLaunch;
			} catch {
				return false;
			}
		}

		try {
			return await isEnabled();
		} catch {
			return stored;
		}
	} catch {
		return DEFAULT_SETTINGS.autoLaunch;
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

/** Stored value, else Rust default. Never throws. */
export async function loadAlwaysOnTop(): Promise<boolean> {
	try {
		const store = await getStore();
		const value = await store.get<boolean>("alwaysOnTop");
		if (typeof value === "boolean") {
			return value;
		}
	} catch {
		// Prefer Rust default when the store is unavailable.
	}

	return (await getNativeSettingsDefaults()).alwaysOnTop;
}

/** Apply always-on-top to the current window without rewriting the store. */
export async function applyAlwaysOnTop(value: boolean): Promise<void> {
	await getCurrentWindow().setAlwaysOnTop(value);
}

export async function setAlwaysOnTop(value: boolean): Promise<void> {
	await applyAlwaysOnTop(value);
	const store = await getStore();
	await store.set("alwaysOnTop", value);
}

/** Stored value, else Rust default. Never throws. */
export async function loadLaunchHidden(): Promise<boolean> {
	try {
		const store = await getStore();
		const value = await store.get<boolean>("launchHidden");
		if (typeof value === "boolean") {
			return value;
		}
	} catch {
		// Prefer Rust default when the store is unavailable.
	}

	return (await getNativeSettingsDefaults()).launchHidden;
}

/** Persist only — takes effect on the next cold launch of the overlay. */
export async function setLaunchHidden(value: boolean): Promise<void> {
	const store = await getStore();
	await store.set("launchHidden", value);
}

type StoredShortcuts = {
	overlayVisibility?: unknown;
	overlayInteractive?: unknown;
};

/** Stored value, else Rust default. Never throws. */
export async function loadOverlayVisibilityShortcut(): Promise<string> {
	try {
		const store = await getStore();
		const shortcuts = await store.get<StoredShortcuts>("shortcuts");
		const nested = shortcuts?.overlayVisibility;
		if (typeof nested === "string" && nested.length > 0) {
			return nested;
		}
	} catch {
		// Prefer Rust default when the store is unavailable.
	}

	return (await getNativeSettingsDefaults()).overlayVisibilityShortcut;
}

/** Remap the always-on show/hide shortcut via Rust (re-registers globally). */
export async function setOverlayVisibilityShortcut(
	shortcut: string,
): Promise<string> {
	return invoke<string>("set_overlay_visibility_shortcut", { shortcut });
}

/** Stored value, else Rust default. Never throws. */
export async function loadOverlayInteractiveShortcut(): Promise<string> {
	try {
		const store = await getStore();
		const shortcuts = await store.get<StoredShortcuts>("shortcuts");
		const nested = shortcuts?.overlayInteractive;
		if (typeof nested === "string" && nested.length > 0) {
			return nested;
		}
	} catch {
		// Prefer Rust default when the store is unavailable.
	}

	return (await getNativeSettingsDefaults()).overlayInteractiveShortcut;
}

/** Remap the interactive-mode shortcut via Rust (re-registers globally). */
export async function setOverlayInteractiveShortcut(
	shortcut: string,
): Promise<string> {
	return invoke<string>("set_overlay_interactive_shortcut", { shortcut });
}

/**
 * Convert a keyboard event into a Tauri / global-hotkey accelerator string.
 * Uses `event.code` (`KeyD`, `Digit1`, `Space`) — that matches `global-hotkey`'s
 * `Code` names (aliases like `D` / `1` also work).
 */
export function keyboardEventToAccelerator(
	event: KeyboardEvent,
): string | null {
	if (event.repeat) return null;

	const modifiers: string[] = [];
	if (event.ctrlKey) modifiers.push("Control");
	if (event.altKey) modifiers.push("Alt");
	if (event.shiftKey) modifiers.push("Shift");
	if (event.metaKey) modifiers.push("Super");

	if (
		event.key === "Control" ||
		event.key === "Alt" ||
		event.key === "Shift" ||
		event.key === "Meta"
	) {
		return null;
	}

	if (modifiers.length === 0) return null;

	return [...modifiers, event.code].join("+");
}
