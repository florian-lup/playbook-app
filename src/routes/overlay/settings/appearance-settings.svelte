<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";

	let {
		opacity = $bindable(70),
		theme = $bindable("system"),
	}: {
		opacity?: number;
		theme?: string;
	} = $props();
</script>

<Field.Group>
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
