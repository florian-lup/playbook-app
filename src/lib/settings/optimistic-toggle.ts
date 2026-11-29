import { tick } from "svelte";

/**
 * Optimistically flip a boolean setting, revert on save failure, and track pending.
 * Ignores clicks while a save is already in flight (no `disabled` / not-allowed cursor).
 *
 * The switch flips itself before this runs. A click during a save is put back,
 * after a tick so the control actually receives the corrected value.
 */
export async function applyOptimisticToggle(options: {
	checked: boolean;
	get: () => boolean;
	set: (value: boolean) => void;
	isPending: () => boolean;
	setPending: (pending: boolean) => void;
	save: (value: boolean) => Promise<void>;
}): Promise<void> {
	if (options.isPending()) {
		if (options.checked === options.get()) return;
		// The in-flight save may still publish its result. Show that result,
		// not the extra click, once the control can accept a new value.
		await tick();
		const published = options.get();
		if (published === options.checked) return;
		options.set(options.checked);
		await tick();
		options.set(published);
		return;
	}

	const previous = options.get();
	options.set(options.checked);
	options.setPending(true);
	try {
		await options.save(options.checked);
	} catch {
		options.set(previous);
	} finally {
		options.setPending(false);
	}
}
