<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";

	let {
		alwaysOnTop = $bindable(true),
		launchAtStartup = $bindable(false),
	}: {
		alwaysOnTop?: boolean;
		launchAtStartup?: boolean;
	} = $props();
</script>

<Field.Group>
	<Field.Field orientation="horizontal">
		<Field.Content>
			<Field.Label for="always-on-top">Always on top</Field.Label>
			<Field.Description>Keep the overlay above other windows.</Field.Description>
		</Field.Content>
		<Switch id="always-on-top" bind:checked={alwaysOnTop} />
	</Field.Field>

	<Field.Field orientation="horizontal">
		<Field.Content>
			<Field.Label for="launch-at-startup">Launch at startup</Field.Label>
			<Field.Description>Open Playbook when you sign in.</Field.Description>
		</Field.Content>
		<Switch id="launch-at-startup" bind:checked={launchAtStartup} />
	</Field.Field>
</Field.Group>
