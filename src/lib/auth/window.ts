import { invoke } from "@tauri-apps/api/core";

type SwitchCommand = "show_auth" | "show_overlay";

/** Rust refused a window switch, or could not complete it. */
export class WindowSwitchError extends Error {
	constructor(command: SwitchCommand, cause: unknown) {
		super(`${command} failed`, { cause });
		this.name = "WindowSwitchError";
	}
}

/**
 * Serialize all window switches (any direction) so opposite invokes
 * can't race. A failed switch rejects with `WindowSwitchError` for its
 * callers only; switches queued after it still run.
 */
let switchChain: Promise<void> = Promise.resolve();

/** The switch at the end of the chain, while it has not finished. */
let lastQueued: { command: SwitchCommand; done: Promise<void> } | null = null;

function enqueueSwitch(command: SwitchCommand): Promise<void> {
	// Asking again for the switch that is already last in line changes
	// nothing, so share its result instead of invoking twice.
	if (lastQueued?.command === command) return lastQueued.done;

	const done = switchChain.then(async () => {
		try {
			await invoke<void>(command);
		} catch (cause) {
			throw new WindowSwitchError(command, cause);
		}
	});
	const entry = { command, done };
	const settle = () => {
		if (lastQueued === entry) lastQueued = null;
	};
	lastQueued = entry;
	switchChain = done.then(settle, settle);
	return done;
}

export function showAuthWindow() {
	return enqueueSwitch("show_auth");
}

export function showOverlayWindow() {
	return enqueueSwitch("show_overlay");
}
