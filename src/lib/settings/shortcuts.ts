import { invoke } from "@tauri-apps/api/core";

/**
 * Paint placeholders when a Rust shortcut loader fails — keep in sync with
 * `DEFAULT_*_SHORTCUT` in `src-tauri/src/shortcuts/kinds.rs`.
 */
export const DEFAULT_SHORTCUTS = {
	overlayVisibility: "Control+Space",
	overlayInteractive: "Shift+Space",
	dictation: "Control+Shift+Space",
	newChat: "Control+Shift+N",
} as const;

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
