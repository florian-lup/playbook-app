<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import { applyOptimisticToggle } from "$lib/settings/optimistic-toggle";
	import {
		DEFAULT_SETTINGS,
		saveSoundEffects,
		setAlwaysOnTop,
		setAutoLaunch,
		setLaunchHidden,
	} from "$lib/settings/store";

	let {
		soundEffects = $bindable(false),
		// Parent always binds loaded values; these are unbound fallbacks only.
		alwaysOnTop = $bindable(true),
		launchHidden = $bindable(false),
		autoLaunch = $bindable(DEFAULT_SETTINGS.autoLaunch),
	}: {
		soundEffects?: boolean;
		alwaysOnTop?: boolean;
		launchHidden?: boolean;
		autoLaunch?: boolean;
	} = $props();

	let soundEffectsPending = $state(false);
	let alwaysOnTopPending = $state(false);
	let launchHiddenPending = $state(false);
	let autoLaunchPending = $state(false);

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
</script>

<Field.Group>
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
