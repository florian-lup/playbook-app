import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { load, type Store } from "@tauri-apps/plugin-store";

export type ShortcutSettings = {
	overlayVisibility: string;
};

export type AppSettings = {
	soundEffects: boolean;
	autoLaunch: boolean;
	alwaysOnTop: boolean;
	shortcuts: ShortcutSettings;
};

export const DEFAULT_SETTINGS: AppSettings = {
	soundEffects: false,
	autoLaunch: true,
	alwaysOnTop: true,
	shortcuts: {
		overlayVisibility: "Control+Space",
	},
};

let storePromise: Promise<Store> | null = null;

function getStore(): Promise<Store> {
	if (!storePromise) {
		storePromise = load("settings.json", { autoSave: true });
	}
	return storePromise;
}

export async function loadSoundEffects(): Promise<boolean> {
	const store = await getStore();
	const value = await store.get<boolean>("soundEffects");
	return typeof value === "boolean" ? value : DEFAULT_SETTINGS.soundEffects;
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

export async function loadAlwaysOnTop(): Promise<boolean> {
	const store = await getStore();
	const value = await store.get<boolean>("alwaysOnTop");
	return typeof value === "boolean" ? value : DEFAULT_SETTINGS.alwaysOnTop;
}

export async function setAlwaysOnTop(value: boolean): Promise<void> {
	await getCurrentWindow().setAlwaysOnTop(value);
	const store = await getStore();
	await store.set("alwaysOnTop", value);
}

type StoredShortcuts = {
	overlayVisibility?: unknown;
};

export async function loadOverlayVisibilityShortcut(): Promise<string> {
	const store = await getStore();
	const shortcuts = await store.get<StoredShortcuts>("shortcuts");
	const nested = shortcuts?.overlayVisibility;
	if (typeof nested === "string" && nested.length > 0) {
		return nested;
	}

	return DEFAULT_SETTINGS.shortcuts.overlayVisibility;
}

/** Remap the always-on show/hide shortcut via Rust (re-registers globally). */
export async function setOverlayVisibilityShortcut(
	shortcut: string,
): Promise<string> {
	return invoke<string>("set_overlay_visibility_shortcut", { shortcut });
}

/** Convert a keyboard event into a Tauri / global-hotkey accelerator string. */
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
