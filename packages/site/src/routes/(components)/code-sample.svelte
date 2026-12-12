<script lang="ts" module>
	import { Check, Copy } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { highlight } from '#lib/ui/components/code-editor';
</script>

<script lang="ts">
	let { title, code, shell = false }: { title: string; code: string; shell?: boolean } = $props();
	let feedback = $state('');
	const tokens = $derived(highlight(code, shell ? 'text' : 'typescript'));
	async function copy() {
		try {
			await navigator.clipboard.writeText(code);
			feedback = 'Copied';
		} catch {
			feedback = 'Select the code to copy it manually.';
		}
	}
</script>

<figure
	class="min-w-0 overflow-hidden rounded-lg border border-ink-outline bg-ink-surface-bright shadow-sheet"
>
	<figcaption
		class="flex items-center justify-between border-b border-ink-outline bg-ink-surface px-4 py-1.5 font-code text-ui font-bold"
	>
		{title}
		<Button variant="ghost" size="icon" aria-label={`Copy ${title}`} onclick={copy}>
			{#if feedback === 'Copied'}<Check aria-hidden="true" class="size-4" />{:else}<Copy
					aria-hidden="true"
					class="size-4"
				/>{/if}
		</Button>
	</figcaption>
	<pre class="overflow-x-auto p-4 font-code text-sm leading-relaxed sm:text-code"><code
			>{#each tokens as token (token.from)}<span class={token.className}>{token.text}</span
				>{/each}</code
		></pre>
	<span
		role="status"
		class={feedback === 'Copied' || !feedback ? 'sr-only' : 'block px-4 pb-2 text-sm'}
		>{feedback}</span
	>
</figure>
