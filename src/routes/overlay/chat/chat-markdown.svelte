<script lang="ts">
	import CheckIcon from "@lucide/svelte/icons/check";
	import CopyIcon from "@lucide/svelte/icons/copy";
	import { openUrl } from "@tauri-apps/plugin-opener";
	import type { Snippet } from "svelte";
	import { Streamdown } from "svelte-streamdown";
	import { Button } from "$lib/components/ui/button/index.js";
	import { Spinner } from "$lib/components/ui/spinner/index.js";

	let {
		content,
		streaming = false,
	}: {
		content: string;
		/**
		 * The reply is still arriving. Unfinished Markdown is closed for
		 * display, and only the tail of the text is re-parsed.
		 */
		streaming?: boolean;
	} = $props();

	/** Protocols the overlay is allowed to hand to the system. */
	const LINK_PREFIXES = ["https://", "http://", "mailto:"];

	/**
	 * Compact overlay scale. Later classes win over the shadcn theme, so
	 * margins and heading sizes from that theme are cleared here.
	 */
	const theme = {
		h1: { base: "mt-0 mb-0 text-base font-semibold text-foreground" },
		h2: { base: "mt-0 mb-0 text-sm font-semibold text-foreground" },
		h3: { base: "mt-0 mb-0 text-sm font-semibold text-foreground" },
		h4: { base: "mt-0 mb-0 text-sm font-semibold text-foreground" },
		h5: { base: "mt-0 mb-0 text-sm font-semibold text-foreground" },
		h6: { base: "mt-0 mb-0 text-sm font-semibold text-foreground" },
		paragraph: { base: "text-foreground leading-relaxed" },
		ul: { base: "my-0 ml-5 list-outside list-disc whitespace-normal" },
		ol: { base: "my-0 ml-5 list-outside list-decimal whitespace-normal" },
		li: { base: "py-0.5" },
		blockquote: {
			base: "my-0 border-l-2 border-border pl-3 text-muted-foreground italic",
		},
		codespan: {
			base: "rounded bg-background/70 px-1 py-0.5 font-mono text-[0.9em] text-foreground",
		},
		hr: { base: "my-0 border-border" },
		table: {
			base: "my-0 max-w-full overflow-x-auto rounded-md border border-border",
		},
		td: {
			base: "min-w-0 max-w-none px-2 py-1.5 text-xs break-words text-foreground",
		},
		th: {
			base: "min-w-0 max-w-none px-2 py-1.5 text-xs font-medium break-words text-foreground",
		},
		image: { base: "my-0" },
	};

	let copiedSource = $state<string | null>(null);
	let copiedTimer: ReturnType<typeof setTimeout> | undefined;

	function openExternal(event: MouseEvent, href: string) {
		event.preventDefault();
		if (!/^(https?:|mailto:)/i.test(href)) return;
		void openUrl(href).catch((error) => {
			console.error("[chat] couldn't open link", error);
		});
	}

	function copyCode(source: string) {
		void navigator.clipboard.writeText(source).then(
			() => {
				copiedSource = source;
				clearTimeout(copiedTimer);
				copiedTimer = setTimeout(() => {
					if (copiedSource === source) copiedSource = null;
				}, 2000);
			},
			() => {},
		);
	}
</script>

{#snippet link({
	href,
	children,
	token,
}: {
	/** Sanitized address from the renderer. Absent on an unfinished link. */
	href?: string | null;
	children: Snippet;
	token: { title?: string | null };
})}
	{#if href && /^(https?:|mailto:)/i.test(href)}
		<a
			{href}
			title={token.title}
			class="cursor-pointer font-medium text-primary underline wrap-anywhere hover:text-primary/80"
			onclick={(event) => openExternal(event, href)}
			onauxclick={(event) => openExternal(event, href)}
		>
			{@render children()}
		</a>
	{:else}
		{@render children()}
	{/if}
{/snippet}

{#snippet code({ token }: { token: { text: string; lang?: string } })}
	{@const source = token.text.replace(/\n+$/, "")}
	{@const copied = copiedSource === source}
	<div
		class="flex w-full min-w-0 flex-col overflow-hidden rounded-md border border-border"
	>
		<div
			class="flex items-center justify-between gap-2 bg-background/50 px-2 py-0.5"
		>
			<span class="font-mono text-xs text-muted-foreground lowercase"
				>{token.lang}</span
			>
			<Button
				type="button"
				variant="ghost"
				size="icon-xs"
				class="rounded-md"
				aria-label={copied ? "Copied" : "Copy code"}
				onclick={() => copyCode(source)}
			>
				{#if copied}
					<CheckIcon />
				{:else}
					<CopyIcon />
				{/if}
			</Button>
		</div>
		<pre
			class="overflow-x-auto bg-background/70 p-2 font-mono text-xs text-foreground"><code
				>{source}</code
			></pre>
	</div>
{/snippet}

{#if streaming && content.length === 0}
	<p class="flex items-center gap-2 text-muted-foreground">
		<Spinner role="presentation" aria-hidden="true" />
		<span role="status">Searching…</span>
	</p>
{:else}
	<Streamdown
		{content}
		{theme}
		{link}
		{code}
		baseTheme="shadcn"
		class="flex min-w-0 flex-col gap-2 wrap-anywhere"
		static={!streaming}
		parseIncompleteMarkdown={streaming}
		allowedLinkPrefixes={LINK_PREFIXES}
		allowedImagePrefixes={["https://", "http://"]}
		codeBlockMaxHeight="10rem"
		tableMaxHeight="10rem"
		controls={false}
	/>
{/if}
