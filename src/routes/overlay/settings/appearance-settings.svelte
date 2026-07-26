<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import { applyOptimisticToggle } from "$lib/settings/optimistic-toggle";
	import { saveSoundEffects } from "$lib/settings/store";

	let {
		soundEffects = $bindable(false),
		opacity = $bindable(70),
		theme = $bindable("system"),
	}: {
		soundEffects?: boolean;
		opacity?: number;
		theme?: string;
	} = $props();

	let soundEffectsPending = $state(false);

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

	<Field.Field>
		<Field.Label for="opacity">Overlay opacity</Field.Label>
		<Field.Description>{opacity}%</Field.Description>
		<Slider
			id="opacity"
			type="single"
			bind:value={opacity}
			min={20}
			max={100}
			step={1}
		/>
	</Field.Field>

	<Field.Field>
		<Field.Label>Theme</Field.Label>
		<ToggleGroup.Root
			type="single"
			variant="outline"
			size="sm"
			bind:value={theme}
		>
			<ToggleGroup.Item value="system">System</ToggleGroup.Item>
			<ToggleGroup.Item value="light">Light</ToggleGroup.Item>
			<ToggleGroup.Item value="dark">Dark</ToggleGroup.Item>
		</ToggleGroup.Root>
	</Field.Field>
</Field.Group>
