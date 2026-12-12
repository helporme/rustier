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
		class="code-block my-7 overflow-hidden rounded-lg border border-ink-outline bg-ink-surface-bright"
	>
		{#if title || (!nocopy && code !== undefined)}
			<div
				class="flex items-center justify-between border-b border-ink-outline bg-ink-surface px-4 py-1.5"
			>
				<span class="font-code text-ui font-bold">{title ?? 'Code'}</span>
				{#if !nocopy && code !== undefined}
					<Button
						variant="ghost"
						size="icon"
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
			</div>{/if}
		{@render children?.()}
		{#if caption}<div class="px-4 pb-3 text-ui text-on-ink-surface-variant">{caption}</div>{/if}
		<span role="status" class={status === 'Copy failed' ? 'block px-4 pb-3 text-ui' : 'sr-only'}
			>{status}</span
		>
	</div>
{/if}
