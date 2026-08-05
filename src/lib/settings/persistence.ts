import { load, type Store } from "@tauri-apps/plugin-store";

let storePromise: Promise<Store> | null = null;

/** Shared `settings.json` handle (JS-owned keys only). */
export function getStore(): Promise<Store> {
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
export async function loadStoreValue<T>(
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

export async function saveStoreValue(
	key: string,
	value: unknown,
): Promise<void> {
	const store = await getStore();
	await store.set(key, value);
}
