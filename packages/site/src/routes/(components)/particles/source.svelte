<script lang="ts" module>
	import { Hammer, RotateCcw, X } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import EditorTabs from '../editor-tabs.svelte';
	import CopyButton from '../copy-button.svelte';
	import type { ParticleExample } from './example.svelte';
</script>

<script lang="ts">
	let { example }: { example: ParticleExample } = $props();

	function shortcut(element: HTMLElement) {
		function build(event: KeyboardEvent) {
			if (event.key === 'Enter' && (event.metaKey || event.ctrlKey) && !event.isComposing) {
				event.preventDefault();
				event.stopPropagation();
				void example.build();
			}
		}
		element.addEventListener('keydown', build, true);
		return () => element.removeEventListener('keydown', build, true);
	}
</script>

<EditorTabs
	label="Particle simulation source"
	names={Object.keys(example.files)}
	bind:selected={example.selected}
	placement="shrink-0 overflow-hidden max-lg:mb-4 lg:ml-[2.4vw] lg:h-[calc(3.75rem*var(--gutter))] lg:opacity-(--reveal)"
>
	<div class="min-h-0 flex-1" {@attach shortcut}>
		{#key example.selected}
			<CodeEditor
				bind:value={example.files[example.selected]}
				language={example.selected === 'particles.rs' ? 'rust' : 'typescript'}
				label={`${example.selected} editor`}
				enhancement="none"
				class="lg:[&_:is(pre,textarea)]:pr-0! lg:[&_:is(pre,textarea)]:pl-[calc(2.4vw*var(--gutter))]! lg:[&_[data-line-numbers]]:w-[1.65vw] lg:[&_[data-line-numbers]]:bg-editor-paper! lg:[&_[data-line-numbers]]:pr-0 lg:[&_[data-line-numbers]]:opacity-[calc(.65*var(--reveal))]"
			/>
		{/key}
	</div>
	{#if example.error}
		<div
			class="relative max-h-[34%] overflow-auto border-t border-print/15 py-3 pr-10 max-lg:pl-4 lg:ml-[2.4vw] lg:max-h-[calc(34%*var(--reveal))] lg:py-[calc(.75rem*var(--reveal))] lg:opacity-(--reveal)"
		>
			<pre
				role="alert"
				class="font-code text-base wrap-anywhere whitespace-pre-wrap text-editor-error">{example.error}</pre>
			<Button
				variant="ghost"
				size="icon"
				class="absolute top-2 right-0"
				aria-label="Dismiss error"
				onclick={() => (example.error = '')}><X /></Button
			>
		</div>
	{/if}
	<div
		class="flex shrink-0 items-center justify-end gap-1 overflow-hidden py-2 pr-2 font-grotesk text-sm max-lg:border-t max-lg:border-print/15 lg:ml-[2.4vw] lg:h-[calc(3.5rem*var(--gutter))] lg:py-0 lg:text-key lg:opacity-(--reveal)"
	>
		<Button
			variant="ghost"
			size="icon"
			class="size-11 cursor-pointer rounded-full focus-visible:outline-signal lg:size-9 lg:focus-visible:outline-print"
			aria-label="Reset example"
			title="Reset example"
			onclick={example.reset}><RotateCcw class="size-5" /></Button
		>
		{#key example.files[example.selected]}<CopyButton
				value={example.files[example.selected]}
				label={example.selected}
			/>{/key}
		<Button
			variant="ghost"
			class="ml-1 cursor-pointer rounded-full bg-key px-4 font-grotesk font-medium text-paper hover:bg-key/85 focus-visible:outline-print"
			aria-keyshortcuts="Control+Enter Meta+Enter"
			title="Build (⌘/Ctrl + Enter)"
			loading={example.pending}
			onclick={example.build}
		>
			{#if !example.pending}<Hammer class="size-4" />{/if}Build
		</Button>
	</div>
</EditorTabs>
