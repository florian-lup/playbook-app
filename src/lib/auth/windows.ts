import { invoke } from "@tauri-apps/api/core";

export async function showAuthWindow() {
	await invoke("show_auth");
}

export async function showOverlayWindow() {
	await invoke("show_overlay");
}
