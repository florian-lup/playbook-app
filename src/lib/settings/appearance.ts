import { loadStoreValue, saveStoreValue } from "$lib/settings/persistence";

/** Light/dark appearance mode (no OS system preference). */
export type Mode = "light" | "dark";

/** Color palette — independent of light/dark mode. */
export const THEMES = ["neutral", "cyan", "emerald", "amber", "rose"] as const;
export type Theme = (typeof THEMES)[number];

/** Overlay panel background opacity percent (slider range 20–100). */
export const OVERLAY_OPACITY_MIN = 20;
export const OVERLAY_OPACITY_MAX = 100;

/**
 * Defaults for JS-owned appearance settings.
 * Model: missing store key → default; user change → persist override.
 */
export const DEFAULT_APPEARANCE = {
	mode: "dark" as Mode,
	theme: "neutral" as Theme,
	overlayOpacity: 50,
	/** Message bubbles stay solid until the user opts in. */
	transparentChatBubbles: false,
};

function clampOverlayOpacity(value: number): number {
	if (!Number.isFinite(value)) return DEFAULT_APPEARANCE.overlayOpacity;
	return Math.min(
		OVERLAY_OPACITY_MAX,
		Math.max(OVERLAY_OPACITY_MIN, Math.round(value)),
	);
}

function parseMode(value: unknown): Mode | null {
	return value === "light" || value === "dark" ? value : null;
}

/** Toggle the `.dark` class on `<html>` (matches `app.css` / shadcn). */
export function applyMode(mode: Mode): void {
	document.documentElement.classList.toggle("dark", mode === "dark");
}

export async function loadMode(): Promise<Mode> {
	return loadStoreValue("mode", DEFAULT_APPEARANCE.mode, parseMode);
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
	return loadStoreValue("theme", DEFAULT_APPEARANCE.theme, parseTheme);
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
		DEFAULT_APPEARANCE.overlayOpacity,
		(value) => (typeof value === "number" ? clampOverlayOpacity(value) : null),
	);
}

export async function saveOverlayOpacity(value: number): Promise<void> {
	await saveStoreValue("overlayOpacity", clampOverlayOpacity(value));
}

/** Toggle `data-transparent-bubbles` on `<html>` (see `.chat-bubble-*` in `app.css`). */
export function applyTransparentChatBubbles(value: boolean): void {
	document.documentElement.toggleAttribute("data-transparent-bubbles", value);
}

export async function loadTransparentChatBubbles(): Promise<boolean> {
	return loadStoreValue(
		"transparentChatBubbles",
		DEFAULT_APPEARANCE.transparentChatBubbles,
		(value) => (typeof value === "boolean" ? value : null),
	);
}

export async function saveTransparentChatBubbles(
	value: boolean,
): Promise<void> {
	await saveStoreValue("transparentChatBubbles", value);
}
