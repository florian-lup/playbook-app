import { invoke } from "@tauri-apps/api/core";

/**
 * Serialize all window switches (any direction) so opposite invokes
 * can't race. A rejected invoke (caller webview closed mid-switch) is
 * ignored — the target window is already shown by then.
 */
let switchChain: Promise<void> = Promise.resolve();

function enqueueSwitch(cmd: "show_auth" | "show_overlay"): Promise<void> {
	const next: Promise<void> = switchChain
		.catch(() => {})
		.then(() => invoke<void>(cmd).catch(() => {}));
	switchChain = next;
	return next;
}

export function showAuthWindow() {
	return enqueueSwitch("show_auth");
}

export function showOverlayWindow() {
	return enqueueSwitch("show_overlay");
}
