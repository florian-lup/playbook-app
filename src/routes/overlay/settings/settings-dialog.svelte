<script lang="ts">
	import SettingsIcon from "@lucide/svelte/icons/settings";
	import { buttonVariants } from "$lib/components/ui/button/index.js";
	import * as Dialog from "$lib/components/ui/dialog/index.js";
	import * as Field from "$lib/components/ui/field/index.js";
	import { Slider } from "$lib/components/ui/slider/index.js";
	import { Switch } from "$lib/components/ui/switch/index.js";
	import * as ToggleGroup from "$lib/components/ui/toggle-group/index.js";
	import { cn } from "$lib/utils.js";

	let { soundEffects = $bindable(true) }: { soundEffects?: boolean } = $props();

	let alwaysOnTop = $state(true);
	let launchAtStartup = $state(false);
	let opacity = $state(70);
	let theme = $state("system");
</script>

<Dialog.Root>
	<Dialog.Trigger
		type="button"
		class={cn(
			buttonVariants({ variant: "ghost", size: "icon-sm" }),
			"rounded-md",
		)}
		aria-label="Settings"
	>
		<SettingsIcon />
	</Dialog.Trigger>
	<Dialog.Content
		class="max-h-[calc(100%-2rem)] overflow-y-auto rounded-lg shadow-none ring-0 chat-scrollbar"
	>
		<Dialog.Header>
			<Dialog.Title>Settings</Dialog.Title>
			<Dialog.Description>Manage your Playbook preferences.</Dialog.Description>
		</Dialog.Header>

		<Field.Group>
			<Field.Field orientation="horizontal">
				<Field.Content>
					<Field.Label for="always-on-top">Always on top</Field.Label>
					<Field.Description
						>Keep the overlay above other windows.</Field.Description
					>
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

			<Field.Field orientation="horizontal">
				<Field.Content>
					<Field.Label for="sound-effects">Sound effects</Field.Label>
					<Field.Description>Play audio cues for chat events.</Field.Description
					>
				</Field.Content>
				<Switch id="sound-effects" bind:checked={soundEffects} />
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
	</Dialog.Content>
</Dialog.Root>
