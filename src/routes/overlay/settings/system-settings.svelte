<script lang="ts">
	import { onMount } from "svelte";
	import CheckIcon from "@lucide/svelte/icons/check";
	import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
	import { Button, buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import * as Popover from "$lib/components/ui/popover/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import { applyOptimisticToggle } from "$lib/settings/optimistic-toggle";
	import {
		setOverlayMonitor,
		type MonitorInfo,
	} from "$lib/settings/monitors";
	import {
		getSystemSnapshot,
		invalidateSystemSnapshot,
	} from "$lib/settings/session";
	import {
		saveSoundEffects,
		setAlwaysOnTop,
		setAutoLaunch,
		setHardwareAcceleration,
		setLaunchHidden,
	} from "$lib/settings/system";
	import { cn } from "$lib/utils.js";

	let ready = $state(false);
	let soundEffects = $state(false);
	let alwaysOnTop = $state(false);
	let launchHidden = $state(false);
	let hardwareAcceleration = $state(false);
	let appliedHardwareAcceleration = $state(false);
	let autoLaunch = $state(false);
	let monitors = $state<MonitorInfo[]>([]);
	let overlayMonitor = $state("");

	let soundEffectsPending = $state(false);
	let alwaysOnTopPending = $state(false);
	let launchHiddenPending = $state(false);
	let hardwareAccelerationPending = $state(false);
	let autoLaunchPending = $state(false);
	let displayPending = $state(false);
	let displayOpen = $state(false);

	onMount(() => {
		let cancelled = false;
		void (async () => {
			const snapshot = await getSystemSnapshot();
			if (cancelled) return;
			soundEffects = snapshot.soundEffects;
			alwaysOnTop = snapshot.alwaysOnTop;
			launchHidden = snapshot.launchHidden;
			hardwareAcceleration = snapshot.hardwareAcceleration;
			appliedHardwareAcceleration = snapshot.appliedHardwareAcceleration;
			autoLaunch = snapshot.autoLaunch;
			monitors = snapshot.monitors;
			overlayMonitor = snapshot.overlayMonitor;
			ready = true;
		})();
		return () => {
			cancelled = true;
			invalidateSystemSnapshot();
		};
	});

	const selectedLabel = $derived(
		monitors.find((monitor) => optionValue(monitor) === overlayMonitor)
			?.label ?? "Primary",
	);

	function handleSoundEffectsChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => soundEffects,
			set: (value) => {
				soundEffects = value;
			},
			isPending: () => soundEffectsPending,
			setPending: (pending) => {
				soundEffectsPending = pending;
			},
			save: saveSoundEffects,
		});
	}

	function handleAlwaysOnTopChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => alwaysOnTop,
			set: (value) => {
				alwaysOnTop = value;
			},
			isPending: () => alwaysOnTopPending,
			setPending: (pending) => {
				alwaysOnTopPending = pending;
			},
			save: setAlwaysOnTop,
		});
	}

	function handleLaunchHiddenChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => launchHidden,
			set: (value) => {
				launchHidden = value;
			},
			isPending: () => launchHiddenPending,
			setPending: (pending) => {
				launchHiddenPending = pending;
			},
			save: setLaunchHidden,
		});
	}

	function handleHardwareAccelerationChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => hardwareAcceleration,
			set: (value) => {
				hardwareAcceleration = value;
			},
			isPending: () => hardwareAccelerationPending,
			setPending: (pending) => {
				hardwareAccelerationPending = pending;
			},
			save: setHardwareAcceleration,
		});
	}

	function handleAutoLaunchChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => autoLaunch,
			set: (value) => {
				autoLaunch = value;
			},
			isPending: () => autoLaunchPending,
			setPending: (pending) => {
				autoLaunchPending = pending;
			},
			save: setAutoLaunch,
		});
	}

	async function handleDisplaySelect(next: string) {
		if (displayPending || next === overlayMonitor) {
			displayOpen = false;
			return;
		}
		const previous = overlayMonitor;
		overlayMonitor = next;
		displayOpen = false;
		displayPending = true;
		try {
			await setOverlayMonitor(next === "" ? null : next);
		} catch {
			overlayMonitor = previous;
		} finally {
			displayPending = false;
		}
	}

	function optionValue(monitor: MonitorInfo): string {
		if (monitor.isPrimary) return "";
		return monitor.name ?? "";
	}
</script>

{#if ready}
	<Field.Group>
		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="overlay-display">Display</Field.Label>
				<Field.Description>Choose monitor</Field.Description>
			</Field.Content>
			<Popover.Root bind:open={displayOpen}>
				<Popover.Trigger
					id="overlay-display"
					class={cn(
						buttonVariants({ variant: "outline", size: "sm" }),
						"max-w-40 min-w-28 justify-between gap-2 rounded-2xl font-normal",
					)}
					disabled={displayPending || monitors.length === 0}
					aria-label="Display"
				>
					<span class="truncate">{selectedLabel}</span>
					<ChevronDownIcon data-icon="inline-end" class="opacity-50" />
				</Popover.Trigger>
				<Popover.Content
					align="end"
					class="w-44 gap-1 p-1 rounded-lg shadow-none"
				>
					<Popover.Title class="sr-only">Choose display</Popover.Title>
					{#each monitors as monitor (optionValue(monitor) + monitor.label)}
						{@const value = optionValue(monitor)}
						{@const selected = value === overlayMonitor}
						<Button
							type="button"
							variant="ghost"
							size="sm"
							class="w-full justify-start rounded-md"
							disabled={displayPending}
							aria-pressed={selected}
							onclick={() => handleDisplaySelect(value)}
						>
							<span class="truncate">{monitor.label}</span>
							{#if selected}
								<CheckIcon data-icon="inline-end" class="ml-auto opacity-70" />
							{/if}
						</Button>
					{/each}
				</Popover.Content>
			</Popover.Root>
		</Field.Field>

		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="sound-effects">Sound effects</Field.Label>
				<Field.Description>Play audio cues for chat events.</Field.Description>
			</Field.Content>
			<Switch
				id="sound-effects"
				checked={soundEffects}
				onCheckedChange={handleSoundEffectsChange}
			/>
		</Field.Field>

		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="always-on-top">Always on top</Field.Label>
				<Field.Description>Keep the overlay above other windows</Field.Description
				>
			</Field.Content>
			<Switch
				id="always-on-top"
				checked={alwaysOnTop}
				onCheckedChange={handleAlwaysOnTopChange}
			/>
		</Field.Field>

		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="launch-hidden">Launch hidden</Field.Label>
				<Field.Description>Overlay stays hidden on launch</Field.Description>
			</Field.Content>
			<Switch
				id="launch-hidden"
				checked={launchHidden}
				onCheckedChange={handleLaunchHiddenChange}
			/>
		</Field.Field>

		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="hardware-acceleration"
					>Hardware acceleration</Field.Label
				>
				<Field.Description>Use GPU for rendering</Field.Description>
			</Field.Content>
			<div class="flex items-center gap-2">
				{#if hardwareAcceleration !== appliedHardwareAcceleration}
					<span class="text-muted-foreground text-xs">Restart</span>
				{/if}
				<Switch
					id="hardware-acceleration"
					checked={hardwareAcceleration}
					onCheckedChange={handleHardwareAccelerationChange}
				/>
			</div>
		</Field.Field>

		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="auto-launch">Auto launch</Field.Label>
				<Field.Description>Launch Playbook on PC startup</Field.Description>
			</Field.Content>
			<Switch
				id="auto-launch"
				checked={autoLaunch}
				onCheckedChange={handleAutoLaunchChange}
			/>
		</Field.Field>
	</Field.Group>
{/if}
