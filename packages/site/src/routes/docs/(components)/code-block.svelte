<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { PlaygroundSnippet } from '#lib/ui/components/playground-snippet';
	import type { Snippet } from 'svelte';

	let {
		playground = false,
		code,
		title,
		caption,
		nocopy,
		children
	}: {
		playground?: boolean;
		code?: string;
		title?: string;
		caption?: string;
		nocopy?: boolean | string;
		children?: Snippet;
	} = $props();
	let status = $state('');

	async function copy() {
		if (code === undefined) return;
		try {
			await navigator.clipboard.writeText(code);
			status = 'Copied';
		} catch {
			status = 'Copy failed';
		}
	}
</script>

{#if playground && code !== undefined}
	<div class="my-6"><PlaygroundSnippet source={code} filename={title} /></div>
{:else}
	<div
		class="code-block group relative my-6 overflow-hidden rounded-lg border border-ink-outline bg-ink-surface-bright"
	>
		{#if !nocopy && code !== undefined}
			<Button
				variant="ghost"
				size="icon"
				class="absolute top-2 right-2 z-10 rounded-sm border-0 bg-ink-surface hover:bg-ink-outline pointer-fine:pointer-events-none pointer-fine:opacity-0 pointer-fine:group-focus-within:pointer-events-auto pointer-fine:group-focus-within:opacity-100 pointer-fine:group-hover:pointer-events-auto pointer-fine:group-hover:opacity-100"
				aria-label={title ? `Copy code of ${title}` : 'Copy code'}
				title="Copy code"
				onclick={copy}
			>
				{#if status === 'Copied'}<Check aria-hidden="true" class="size-4" />{:else}<Copy
						aria-hidden="true"
						class="size-4"
					/>{/if}
			</Button>
		{/if}
		{@render children?.()}
		{#if caption}<div class="px-4 pb-3 text-ui text-on-ink-surface-variant">{caption}</div>{/if}
		<span role="status" class={status === 'Copy failed' ? 'block px-4 pb-3 text-ui' : 'sr-only'}
			>{status}</span
		>
	</div>
{/if}
