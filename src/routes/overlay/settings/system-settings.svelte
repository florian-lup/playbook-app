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
		setGameDetection,
		setLaunchHidden,
	} from "$lib/settings/system";
	import { cn } from "$lib/utils.js";

	let ready = $state(false);
	let soundEffects = $state(false);
	let alwaysOnTop = $state(false);
	let launchHidden = $state(false);
	let autoLaunch = $state(false);
	let gameDetection = $state(false);
	let monitors = $state<MonitorInfo[]>([]);
	let overlayMonitor = $state("");

	let soundEffectsPending = $state(false);
	let alwaysOnTopPending = $state(false);
	let launchHiddenPending = $state(false);
	let autoLaunchPending = $state(false);
	let gameDetectionPending = $state(false);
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
			autoLaunch = snapshot.autoLaunch;
			gameDetection = snapshot.gameDetection;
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

	function handleGameDetectionChange(checked: boolean) {
		return applyOptimisticToggle({
			checked,
			get: () => gameDetection,
			set: (value) => {
				gameDetection = value;
			},
			isPending: () => gameDetectionPending,
			setPending: (pending) => {
				gameDetectionPending = pending;
			},
			save: setGameDetection,
		});
	}

	async function handleDisplaySelect(next: string) {
		displayOpen = false;
		// Picking the current choice again still runs: the overlay may have been
		// dragged elsewhere, and this moves it back.
		if (displayPending) return;
		const previous = overlayMonitor;
		overlayMonitor = next;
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
				<Field.Description
					>Keep the overlay hidden when Playbook starts with your PC</Field.Description
				>
			</Field.Content>
			<Switch
				id="launch-hidden"
				checked={launchHidden}
				onCheckedChange={handleLaunchHiddenChange}
			/>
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

		<Field.Field orientation="horizontal">
			<Field.Content>
				<Field.Label for="game-detection">Game detection</Field.Label>
				<Field.Description>Identify the game you're playing</Field.Description>
			</Field.Content>
			<Switch
				id="game-detection"
				checked={gameDetection}
				onCheckedChange={handleGameDetectionChange}
			/>
		</Field.Field>
	</Field.Group>
{/if}
