import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { load, type Store } from "@tauri-apps/plugin-store";

/** Light/dark appearance mode (no OS system preference). */
export type Mode = "light" | "dark";

/** Color palette — independent of light/dark mode. */
export const THEMES = ["neutral", "cyan", "emerald", "amber", "rose"] as const;
export type Theme = (typeof THEMES)[number];

/** Overlay panel background opacity percent (slider range 20–100). */
export const OVERLAY_OPACITY_MIN = 20;
export const OVERLAY_OPACITY_MAX = 100;

/**
 * Defaults for UI-owned settings (`soundEffects`, `autoLaunch`, `mode`, `theme`, `overlayOpacity`).
 * `alwaysOnTop` / `launchHidden` / `hardwareAcceleration` are paint placeholders
 * until Rust loaders resolve — keep those in sync with `DEFAULT_*` in
 * `src-tauri/src/settings.rs`.
 * Native settings are read/written only via Rust commands (not the JS store).
 *
 * Model: missing store key → default; user change → persist override.
 */
export const DEFAULT_SETTINGS: {
	soundEffects: boolean;
	autoLaunch: boolean;
	alwaysOnTop: boolean;
	launchHidden: boolean;
	hardwareAcceleration: boolean;
	mode: Mode;
	theme: Theme;
	overlayOpacity: number;
} = {
	soundEffects: false,
	autoLaunch: true,
	alwaysOnTop: true,
	launchHidden: false,
	hardwareAcceleration: true,
	mode: "dark",
	theme: "neutral",
	overlayOpacity: 50,
};

/**
 * Paint placeholders when a Rust shortcut loader fails — keep in sync with
 * `DEFAULT_*_SHORTCUT` in `src-tauri/src/settings.rs`.
 */
export const DEFAULT_SHORTCUTS = {
	overlayVisibility: "Control+Space",
	overlayInteractive: "Shift+Space",
	dictation: "Control+Shift+Space",
	newChat: "Control+Shift+N",
} as const;

function clampOverlayOpacity(value: number): number {
	if (!Number.isFinite(value)) return DEFAULT_SETTINGS.overlayOpacity;
	return Math.min(
		OVERLAY_OPACITY_MAX,
		Math.max(OVERLAY_OPACITY_MIN, Math.round(value)),
	);
}

let storePromise: Promise<Store> | null = null;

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

/** Read a JS-store key; missing/invalid values and store failures fall back to `fallback`. */
async function loadStoreValue<T>(
	key: string,
	fallback: T,
	parse: (value: unknown) => T | null,
): Promise<T> {
	try {
		const store = await getStore();
		const value = await store.get<unknown>(key);
		return parse(value) ?? fallback;
	} catch {
		return fallback;
	}
}

async function saveStoreValue(key: string, value: unknown): Promise<void> {
	const store = await getStore();
	await store.set(key, value);
}

export async function loadSoundEffects(): Promise<boolean> {
	return loadStoreValue(
		"soundEffects",
		DEFAULT_SETTINGS.soundEffects,
		(value) => (typeof value === "boolean" ? value : null),
	);
}

export async function saveSoundEffects(value: boolean): Promise<void> {
	await saveStoreValue("soundEffects", value);
}

function parseMode(value: unknown): Mode | null {
	return value === "light" || value === "dark" ? value : null;
}

/** Toggle the `.dark` class on `<html>` (matches `app.css` / shadcn). */
export function applyMode(mode: Mode): void {
	document.documentElement.classList.toggle("dark", mode === "dark");
}

export async function loadMode(): Promise<Mode> {
	return loadStoreValue("mode", DEFAULT_SETTINGS.mode, parseMode);
}

export async function saveMode(value: Mode): Promise<void> {
	await saveStoreValue("mode", value);
}

function parseTheme(value: unknown): Theme | null {
	return typeof value === "string" &&
		(THEMES as readonly string[]).includes(value)
		? (value as Theme)
		: null;
}

/** Set `data-theme` on `<html>` (matches palette blocks in `app.css`). */
export function applyTheme(theme: Theme): void {
	document.documentElement.dataset.theme = theme;
}

export async function loadTheme(): Promise<Theme> {
	return loadStoreValue("theme", DEFAULT_SETTINGS.theme, parseTheme);
}

export async function saveTheme(value: Theme): Promise<void> {
	await saveStoreValue("theme", value);
}

/** Set `--overlay-opacity` on `<html>` (percent, consumed by `.overlay-panel`). */
export function applyOverlayOpacity(value: number): void {
	const clamped = clampOverlayOpacity(value);
	document.documentElement.style.setProperty(
		"--overlay-opacity",
		String(clamped),
	);
}

export async function loadOverlayOpacity(): Promise<number> {
	return loadStoreValue(
		"overlayOpacity",
		DEFAULT_SETTINGS.overlayOpacity,
		(value) => (typeof value === "number" ? clampOverlayOpacity(value) : null),
	);
}

export async function saveOverlayOpacity(value: number): Promise<void> {
	await saveStoreValue("overlayOpacity", clampOverlayOpacity(value));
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
	return loadRustBool("get_always_on_top", DEFAULT_SETTINGS.alwaysOnTop);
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
	return loadRustBool("get_launch_hidden", DEFAULT_SETTINGS.launchHidden);
}

/** Persist via Rust — takes effect on the next cold launch of the overlay. */
export async function setLaunchHidden(value: boolean): Promise<void> {
	await setRustBool("set_launch_hidden", value);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadHardwareAcceleration(): Promise<boolean> {
	return loadRustBool(
		"get_hardware_acceleration",
		DEFAULT_SETTINGS.hardwareAcceleration,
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
		DEFAULT_SETTINGS.hardwareAcceleration,
	);
}

export type MonitorInfo = {
	name: string | null;
	label: string;
	isPrimary: boolean;
};

/** Connected monitors for the display picker (primary first). */
export async function listMonitors(): Promise<MonitorInfo[]> {
	return invoke<MonitorInfo[]>("list_monitors");
}

/** Preferred overlay monitor name (`null` = primary). */
export async function loadOverlayMonitor(): Promise<string | null> {
	return invoke<string | null>("get_overlay_monitor");
}

/** Persist preferred monitor and move the overlay there immediately. */
export async function setOverlayMonitor(name: string | null): Promise<void> {
	await invoke("set_overlay_monitor", { name });
}

type ShortcutId = keyof typeof DEFAULT_SHORTCUTS;

const SHORTCUT_COMMANDS: Record<
	ShortcutId,
	{ readonly get: string; readonly set: string }
> = {
	overlayVisibility: {
		get: "get_overlay_visibility_shortcut",
		set: "set_overlay_visibility_shortcut",
	},
	overlayInteractive: {
		get: "get_overlay_interactive_shortcut",
		set: "set_overlay_interactive_shortcut",
	},
	dictation: {
		get: "get_dictation_shortcut",
		set: "set_dictation_shortcut",
	},
	newChat: {
		get: "get_new_chat_shortcut",
		set: "set_new_chat_shortcut",
	},
};

/** Stored override, else Rust default. Falls back to the default on failure. */
async function loadShortcut(id: ShortcutId): Promise<string> {
	try {
		return await invoke<string>(SHORTCUT_COMMANDS[id].get);
	} catch {
		return DEFAULT_SHORTCUTS[id];
	}
}

/** Remap a global shortcut via Rust (re-registers with the OS). */
async function setShortcut(id: ShortcutId, shortcut: string): Promise<string> {
	return invoke<string>(SHORTCUT_COMMANDS[id].set, { shortcut });
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadOverlayVisibilityShortcut(): Promise<string> {
	return loadShortcut("overlayVisibility");
}

/** Remap the always-on show/hide shortcut via Rust (re-registers globally). */
export async function setOverlayVisibilityShortcut(
	shortcut: string,
): Promise<string> {
	return setShortcut("overlayVisibility", shortcut);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadOverlayInteractiveShortcut(): Promise<string> {
	return loadShortcut("overlayInteractive");
}

/** Remap the interactive-mode shortcut via Rust (re-registers globally). */
export async function setOverlayInteractiveShortcut(
	shortcut: string,
): Promise<string> {
	return setShortcut("overlayInteractive", shortcut);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadDictationShortcut(): Promise<string> {
	return loadShortcut("dictation");
}

/** Remap the dictation toggle shortcut via Rust (re-registers globally). */
export async function setDictationShortcut(shortcut: string): Promise<string> {
	return setShortcut("dictation", shortcut);
}

/** Stored override, else Rust default. Falls back to the default on failure. */
export async function loadNewChatShortcut(): Promise<string> {
	return loadShortcut("newChat");
}

/** Remap the new-chat shortcut via Rust (re-registers globally). */
export async function setNewChatShortcut(shortcut: string): Promise<string> {
	return setShortcut("newChat", shortcut);
}

/**
 * Map a `KeyboardEvent.code` / accelerator token to a short key name.
 * `KeyM` → `M`, `Digit1` → `1` (global-hotkey accepts these aliases).
 */
function codeToAcceleratorKey(code: string): string {
	if (/^Key[A-Z]$/.test(code)) {
		return code.slice(3);
	}
	if (/^Digit[0-9]$/.test(code)) {
		return code.slice(5);
	}
	return code;
}

/** Pretty-print an accelerator for the UI (`Control+KeyM` → `Control+M`). */
export function formatAcceleratorForDisplay(accelerator: string): string {
	return accelerator
		.split("+")
		.map((part) => codeToAcceleratorKey(part))
		.join("+");
}

/**
 * Convert a keyboard event into a Tauri / global-hotkey accelerator string.
 * Uses short key aliases (`M`, `1`, `Space`) that global-hotkey accepts.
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

	return [...modifiers, codeToAcceleratorKey(event.code)].join("+");
}
