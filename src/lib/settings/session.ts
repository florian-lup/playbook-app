/**
 * Short-lived snapshots for the open settings dialog.
 * Prefetch on dialog open so section panes can mount without painting defaults.
 */

import {
	loadMode,
	loadOverlayOpacity,
	loadTheme,
	loadTransparentChatBubbles,
	type Mode,
	type Theme,
} from "$lib/settings/appearance";
import {
	listMonitors,
	loadOverlayMonitor,
	type MonitorInfo,
} from "$lib/settings/monitors";
import {
	loadNewChatShortcut,
	loadOverlayInteractiveShortcut,
	loadOverlayVisibilityShortcut,
} from "$lib/settings/shortcuts";
import {
	loadAlwaysOnTop,
	loadAutoLaunch,
	loadGameDetection,
	loadLaunchHidden,
	loadSoundEffects,
} from "$lib/settings/system";

export type AppearanceSnapshot = {
	mode: Mode;
	theme: Theme;
	overlayOpacity: number;
	transparentChatBubbles: boolean;
};

export type SystemSnapshot = {
	soundEffects: boolean;
	alwaysOnTop: boolean;
	launchHidden: boolean;
	autoLaunch: boolean;
	gameDetection: boolean;
	monitors: MonitorInfo[];
	overlayMonitor: string;
};

export type ShortcutsSnapshot = {
	overlayVisibility: string;
	overlayInteractive: string;
	newChat: string;
};

let appearancePromise: Promise<AppearanceSnapshot> | null = null;
let systemPromise: Promise<SystemSnapshot> | null = null;
let shortcutsPromise: Promise<ShortcutsSnapshot> | null = null;

async function loadAppearanceSnapshot(): Promise<AppearanceSnapshot> {
	const [mode, theme, overlayOpacity, transparentChatBubbles] =
		await Promise.all([
			loadMode(),
			loadTheme(),
			loadOverlayOpacity(),
			loadTransparentChatBubbles(),
		]);
	return { mode, theme, overlayOpacity, transparentChatBubbles };
}

async function loadSystemSnapshot(): Promise<SystemSnapshot> {
	const [
		soundEffects,
		alwaysOnTop,
		launchHidden,
		autoLaunch,
		gameDetection,
		monitors,
		selectedMonitor,
	] = await Promise.all([
		loadSoundEffects(),
		loadAlwaysOnTop(),
		loadLaunchHidden(),
		loadAutoLaunch(),
		loadGameDetection(),
		listMonitors().catch(() => [] as MonitorInfo[]),
		loadOverlayMonitor().catch(() => null),
	]);
	return {
		soundEffects,
		alwaysOnTop,
		launchHidden,
		autoLaunch,
		gameDetection,
		monitors,
		overlayMonitor: selectedMonitor ?? "",
	};
}

async function loadShortcutsSnapshot(): Promise<ShortcutsSnapshot> {
	const [overlayVisibility, overlayInteractive, newChat] = await Promise.all([
		loadOverlayVisibilityShortcut(),
		loadOverlayInteractiveShortcut(),
		loadNewChatShortcut(),
	]);
	return { overlayVisibility, overlayInteractive, newChat };
}

/** Drop cached loads (call when the settings dialog opens). */
export function resetSettingsSession(): void {
	appearancePromise = null;
	systemPromise = null;
	shortcutsPromise = null;
}

export function invalidateAppearanceSnapshot(): void {
	appearancePromise = null;
}

export function invalidateSystemSnapshot(): void {
	systemPromise = null;
}

export function invalidateShortcutsSnapshot(): void {
	shortcutsPromise = null;
}

/** Warm all section loads while the category list is visible. */
export function prefetchSettingsSession(): void {
	void getAppearanceSnapshot();
	void getSystemSnapshot();
	void getShortcutsSnapshot();
}

export function getAppearanceSnapshot(): Promise<AppearanceSnapshot> {
	if (!appearancePromise) appearancePromise = loadAppearanceSnapshot();
	return appearancePromise;
}

export function getSystemSnapshot(): Promise<SystemSnapshot> {
	if (!systemPromise) systemPromise = loadSystemSnapshot();
	return systemPromise;
}

export function getShortcutsSnapshot(): Promise<ShortcutsSnapshot> {
	if (!shortcutsPromise) shortcutsPromise = loadShortcutsSnapshot();
	return shortcutsPromise;
}
