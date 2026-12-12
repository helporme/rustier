<script lang="ts">
	import { Play } from '@lucide/svelte';
	import manual from '#lib/assets/manual.svg';
	import { resolve } from '$app/paths';
	import { ThemeToggle } from '#lib/ui/components/theme-toggle';
	import { Button } from '#lib/ui/components/button';
	import SiteBrand from '../../(components)/site-brand.svelte';
	import ExamplePicker from './examples/example-picker.svelte';
	import SavePopover from './snippets/save-popover.svelte';
	import type { Playground } from './playground.svelte';
	let { playground }: { playground: Playground } = $props();
	const pending = $derived(playground.compilation.pending);
</script>

<header
	class="flex min-h-toolbar shrink-0 items-center justify-between gap-1.5 bg-rust-surface px-2 py-2 text-on-ink-surface [view-transition-name:rustier-header] sm:gap-4 sm:px-5 sm:py-3"
>
	<div class="flex min-w-0 flex-1 items-center gap-1 sm:gap-5">
		<h1 class="shrink-0">
			<SiteBrand wordmarkClass="hidden sm:inline" />
			<span class="sr-only">Playground</span>
		</h1>
		<ExamplePicker {playground} />
	</div>
	<div class="flex shrink-0 items-center gap-1 sm:gap-2">
		<Button
			href={resolve('/docs')}
			aria-label="Docs"
			title="Docs"
			variant="ghost"
			class="size-10 p-0 md:w-auto md:px-3"
			><img src={manual} alt="" class="h-5 w-6 shrink-0" /><span class="hidden md:inline">Docs</span
			></Button
		>
		<ThemeToggle class="max-sm:hidden" />
		<SavePopover {playground} />
		<Button
			onclick={playground.run}
			loading={pending}
			aria-busy={pending}
			aria-label={pending ? 'Running…' : 'Run'}
			class="rounded-sm px-3 [view-transition-name:rustier-header-run] sm:min-w-24 sm:px-4"
		>
			{#if !pending}<Play aria-hidden="true" class="size-3 fill-current" />{/if}
			<span class="inline">{pending ? 'Running…' : 'Run'}</span>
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
