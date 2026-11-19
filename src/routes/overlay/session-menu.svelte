<script lang="ts">
	import PowerIcon from "@lucide/svelte/icons/power";
	import LogOutIcon from "@lucide/svelte/icons/log-out";
	import RotateCwIcon from "@lucide/svelte/icons/rotate-cw";
	import { exit, relaunch } from "@tauri-apps/plugin-process";
	import { Button, buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Tooltip from "$lib/components/ui/tooltip/index.js";
	import * as Popover from "$lib/components/ui/popover/index.js";
	import { Separator } from "$lib/components/ui/separator/index.js";
	import { cn } from "$lib/utils.js";
	import { errorMessage } from "$lib/auth/errors";
	import { signOut } from "$lib/auth/session";

	let {
		onerror,
		onbeforeexit,
	}: {
		onerror?: (message: string) => void;
		/** Lets the page finish pending work, such as chat saves, before the app goes away. */
		onbeforeexit?: () => Promise<void>;
	} = $props();

	let open = $state(false);
	let loading = $state(false);

	async function finishPendingWork() {
		try {
			await onbeforeexit?.();
		} catch {
			// Leaving matters more than whatever was still pending.
		}
	}

	async function handleSignOut() {
		open = false;
		loading = true;
		try {
			await finishPendingWork();
			await signOut();
		} catch (e) {
			onerror?.(errorMessage(e, "Failed to sign out"));
		} finally {
			loading = false;
		}
	}

	async function handleRestart() {
		open = false;
		try {
			await finishPendingWork();
			await relaunch();
		} catch (e) {
			onerror?.(errorMessage(e, "Failed to restart"));
		}
	}

	async function handleQuit() {
		open = false;
		try {
			await finishPendingWork();
			await exit(0);
		} catch (e) {
			onerror?.(errorMessage(e, "Failed to quit"));
		}
	}
</script>

<Popover.Root bind:open>
	<Tooltip.Root>
		<Tooltip.Trigger>
			{#snippet child({ props })}
				<Popover.Trigger
					{...props}
					class={cn(
						buttonVariants({ variant: "ghost", size: "icon-sm" }),
						"rounded-md",
					)}
					aria-label="Session menu"
					disabled={loading}
				>
					<PowerIcon />
				</Popover.Trigger>
			{/snippet}
		</Tooltip.Trigger>
		<Tooltip.Content side="bottom">
			<p>Session menu</p>
		</Tooltip.Content>
	</Tooltip.Root>
	<Popover.Content
		align="end"
		class="w-44 gap-1 p-1 rounded-lg shadow-none ring-0"
	>
		<Popover.Title class="sr-only">Session options</Popover.Title>
		<Button
			type="button"
			variant="ghost"
			size="sm"
			class="w-full justify-start rounded-md"
			disabled={loading}
			onclick={handleSignOut}
		>
			<LogOutIcon data-icon="inline-start" />
			Sign out
		</Button>
		<Button
			type="button"
			variant="ghost"
			size="sm"
			class="w-full justify-start rounded-md"
			disabled={loading}
			onclick={handleRestart}
		>
			<RotateCwIcon data-icon="inline-start" />
			Restart
		</Button>
		<Separator />
		<Button
			type="button"
			variant="destructive"
			size="sm"
			class="w-full justify-start rounded-md"
			disabled={loading}
			onclick={handleQuit}
		>
			<PowerIcon data-icon="inline-start" />
			Quit
		</Button>
	</Popover.Content>
</Popover.Root>
