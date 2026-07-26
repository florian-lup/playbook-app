/**
 * Optimistically flip a boolean setting, revert on save failure, and track pending.
 * Ignores clicks while a save is already in flight (no `disabled` / not-allowed cursor).
 */
export async function applyOptimisticToggle(options: {
	checked: boolean;
	get: () => boolean;
	set: (value: boolean) => void;
	isPending: () => boolean;
	setPending: (pending: boolean) => void;
	save: (value: boolean) => Promise<void>;
}): Promise<void> {
	if (options.isPending()) return;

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
