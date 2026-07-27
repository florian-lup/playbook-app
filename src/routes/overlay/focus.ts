import { invoke } from "@tauri-apps/api/core";

/**
 * Release OS focus so the previously focused app (e.g. a game) can regain it.
 * Blurs the active DOM node, then Rust restores the saved HWND and sets
 * focusable false.
 */
export async function releaseOverlayFocus(): Promise<void> {
	const active = document.activeElement;
	if (active instanceof HTMLElement) {
		active.blur();
	}
	await invoke("release_overlay_focus");
}

/** Capture previous foreground app, then allow overlay keyboard focus again. */
export async function enableOverlayFocus(): Promise<void> {
	await invoke("enable_overlay_focus");
}

export function isEditableElement(element: Element | null): boolean {
	if (!(element instanceof HTMLElement)) return false;
	if (element.isContentEditable) return true;
	const tag = element.tagName;
	return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
}
