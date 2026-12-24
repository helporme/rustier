<script lang="ts">
	import { BookOpen, Play } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import CoverHeader from '../../(components)/cover-header.svelte';
	import { Button } from '#lib/ui/components/button';
	import ExamplePicker from './examples/example-picker.svelte';
	import SavePopover from './snippets/save-popover.svelte';
	import type { Playground } from './playground.svelte';
	let { playground }: { playground: Playground } = $props();
	const pending = $derived(playground.compilation.pending);
</script>

<CoverHeader>
	<ExamplePicker {playground} />
	<div class="flex shrink-0 items-center gap-1 sm:gap-2">
		<Button
			href={resolve('/docs')}
			aria-label="Docs"
			variant="ghost"
			class="size-10 rounded-full p-0 font-medium md:w-auto md:px-3"
		>
			<BookOpen aria-hidden="true" class="size-4" /><span class="hidden md:inline">Docs</span>
		</Button>
		<SavePopover {playground} />
		<Button
			variant="ghost"
			onclick={playground.run}
			loading={pending}
			aria-busy={pending}
			aria-label={pending ? 'Running…' : 'Run'}
			class="min-w-16 cursor-pointer rounded-full border-0 bg-signal px-2 font-medium text-key [view-transition-name:rustier-header-run] hover:bg-signal hover:brightness-110 sm:min-w-28 sm:px-5 sm:text-base"
		>
			{#if !pending}<Play aria-hidden="true" class="size-3 fill-current" />{/if}
			<span class={{ 'max-sm:sr-only': pending }}>{pending ? 'Running…' : 'Run'}</span>
		</Button>
	</div>
</CoverHeader>
<div role="status" class="fixed bottom-4 left-1/2 z-50 -translate-x-1/2 text-ui">
	{#if playground.notice}
		<div
			class="flex items-center gap-3 rounded-xl border border-rust-outline bg-rust-surface px-4 py-2 shadow-lg"
		>
			{playground.notice}
			{#if playground.removed}
				<Button variant="outline" onclick={() => playground.undo()}>Undo</Button>
			{/if}
		</div>
	{/if}
</div>
