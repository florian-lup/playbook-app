<script lang="ts">
	import * as Field from "$lib/components/ui/field/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import {
		DEFAULT_SETTINGS,
		setAlwaysOnTop,
		setAutoLaunch,
	} from "$lib/settings/store";

	let {
		alwaysOnTop = $bindable(DEFAULT_SETTINGS.alwaysOnTop),
		autoLaunch = $bindable(DEFAULT_SETTINGS.autoLaunch),
	}: {
		alwaysOnTop?: boolean;
		autoLaunch?: boolean;
	} = $props();

	let alwaysOnTopPending = $state(false);
	let autoLaunchPending = $state(false);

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

	async function handleAutoLaunchChange(checked: boolean) {
		const previous = autoLaunch;
		autoLaunch = checked;
		autoLaunchPending = true;
		try {
			await setAutoLaunch(checked);
		} catch {
			autoLaunch = previous;
		} finally {
			autoLaunchPending = false;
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
			<Field.Label for="auto-launch">Auto launch</Field.Label>
			<Field.Description>Open Playbook on PC startup</Field.Description>
		</Field.Content>
		<Switch
			id="auto-launch"
			checked={autoLaunch}
			disabled={autoLaunchPending}
			onCheckedChange={handleAutoLaunchChange}
		/>
	</Field.Field>
</Field.Group>
