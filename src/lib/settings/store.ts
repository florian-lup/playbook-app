import { getCurrentWindow } from "@tauri-apps/api/window";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { load, type Store } from "@tauri-apps/plugin-store";

export type AppSettings = {
	soundEffects: boolean;
	launchAtStartup: boolean;
	alwaysOnTop: boolean;
};

export const DEFAULT_SETTINGS: AppSettings = {
	soundEffects: false,
	launchAtStartup: true,
	alwaysOnTop: true,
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
export async function loadLaunchAtStartup(): Promise<boolean> {
	const store = await getStore();
	const stored = await store.get<boolean>("launchAtStartup");

	if (typeof stored !== "boolean") {
		try {
			await setLaunchAtStartup(DEFAULT_SETTINGS.launchAtStartup);
			return DEFAULT_SETTINGS.launchAtStartup;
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

export async function setLaunchAtStartup(value: boolean): Promise<void> {
	if (value) {
		await enable();
	} else {
		await disable();
	}

	const store = await getStore();
	await store.set("launchAtStartup", value);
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
