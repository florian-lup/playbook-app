import { invoke } from "@tauri-apps/api/core";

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
