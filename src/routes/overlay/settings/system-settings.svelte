<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import {
		DEFAULT_SETTINGS,
		setAlwaysOnTop,
		setLaunchAtStartup,
	} from "$lib/settings/store";

	let {
		alwaysOnTop = $bindable(DEFAULT_SETTINGS.alwaysOnTop),
		launchAtStartup = $bindable(DEFAULT_SETTINGS.launchAtStartup),
	}: {
		alwaysOnTop?: boolean;
		launchAtStartup?: boolean;
	} = $props();

	let alwaysOnTopPending = $state(false);
	let launchAtStartupPending = $state(false);

	async function handleAlwaysOnTopChange(checked: boolean) {
		const previous = alwaysOnTop;
		alwaysOnTop = checked;
		alwaysOnTopPending = true;
		try {
			await setAlwaysOnTop(checked);
		} catch {
			alwaysOnTop = previous;
		} finally {
			alwaysOnTopPending = false;
		}
	}

	async function handleLaunchAtStartupChange(checked: boolean) {
		const previous = launchAtStartup;
		launchAtStartup = checked;
		launchAtStartupPending = true;
		try {
			await setLaunchAtStartup(checked);
		} catch {
			launchAtStartup = previous;
		} finally {
			launchAtStartupPending = false;
		}
	}
</script>

<Field.Group>
	<Field.Field orientation="horizontal">
		<Field.Content>
			<Field.Label for="always-on-top">Always on top</Field.Label>
			<Field.Description>Keep the overlay above other windows</Field.Description>
		</Field.Content>
		<Switch
			id="always-on-top"
			checked={alwaysOnTop}
			disabled={alwaysOnTopPending}
			onCheckedChange={handleAlwaysOnTopChange}
		/>
	</Field.Field>

	<Field.Field orientation="horizontal">
		<Field.Content>
			<Field.Label for="launch-at-startup">Auto launch</Field.Label>
			<Field.Description>Open Playbook on PC startup</Field.Description>
		</Field.Content>
		<Switch
			id="launch-at-startup"
			checked={launchAtStartup}
			disabled={launchAtStartupPending}
			onCheckedChange={handleLaunchAtStartupChange}
		/>
	</Field.Field>
</Field.Group>
