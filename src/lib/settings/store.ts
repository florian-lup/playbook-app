import { load, type Store } from "@tauri-apps/plugin-store";

export type AppSettings = {
	soundEffects: boolean;
};

export const DEFAULT_SETTINGS: AppSettings = {
	soundEffects: false,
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
