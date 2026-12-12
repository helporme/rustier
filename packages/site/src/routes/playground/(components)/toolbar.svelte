<script lang="ts">
	import { Play } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import SiteBrand from '../../(components)/site-brand.svelte';
	import ExamplePicker from './examples/example-picker.svelte';
	import SavePopover from './snippets/save-popover.svelte';
	import type { Playground } from './playground.svelte';
	let { playground }: { playground: Playground } = $props();
	const pending = $derived(playground.compilation.pending);
</script>

<header
	class="flex min-h-toolbar shrink-0 items-center justify-between gap-2 border-b border-ink-outline bg-rust-surface px-3 py-2 text-on-ink-surface [view-transition-name:rustier-header] sm:gap-4 sm:px-6"
>
	<div class="flex min-w-0 flex-1 items-center gap-2 sm:gap-4">
		<h1 class="flex shrink-0 items-center gap-3">
			<SiteBrand wordmarkClass="hidden sm:inline" />
			<span class="sr-only">playground</span>
		</h1>
		<ExamplePicker {playground} />
	</div>
	<div class="flex shrink-0 items-center gap-2">
		<SavePopover {playground} />
		<Button
			onclick={playground.run}
			disabled={pending}
			aria-busy={pending}
			aria-label={pending ? 'Running…' : 'Run'}
			class="w-10 px-0 [view-transition-name:rustier-header-run] min-[30rem]:w-auto min-[30rem]:px-5"
		>
			<Play aria-hidden="true" class="size-3 fill-current" />
			<span class="hidden min-[30rem]:inline">{pending ? 'Running…' : 'Run'}</span>
		</Button>
	</div>
</header>
<div role="status" class="fixed bottom-4 left-1/2 z-50 -translate-x-1/2 text-ui">
	{#if playground.notice}
		<div
			class="flex items-center gap-3 border border-rust-outline bg-rust-surface px-4 py-2 shadow-lg"
		>
			{playground.notice}
			{#if playground.removed}
				<Button variant="outline" onclick={() => playground.undo()}>Undo</Button>
			{/if}
		</div>
	{/if}
</div>
