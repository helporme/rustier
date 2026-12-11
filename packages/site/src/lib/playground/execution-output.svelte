<script lang="ts" module>
	const runningMessage = 'Running...\n';
</script>

<script lang="ts">
	import type { Compilation } from '#lib/playground/compilation';

	let { compilation, embedded = false }: { compilation: Compilation; embedded?: boolean } =
		$props();
</script>

<section
	aria-label="Run output"
	class={[
		'flex min-h-0 flex-col text-on-ink-surface',
		embedded
			? [
					'border-l-2',
					compilation.status === 'failed' ? 'border-editor-error' : 'border-rust-outline'
				]
			: 'h-full bg-ink-surface-bright'
	]}
>
	<pre
		role="log"
		aria-live="polite"
		class={[
			'min-h-0 flex-1 overflow-auto font-mono text-code whitespace-pre-wrap',
			embedded ? 'max-h-60 px-4 py-2.5' : 'px-6 pt-3 pb-4'
		]}>{#if compilation.pending}{runningMessage}{/if}{#if compilation.output}{compilation.output}{:else if !compilation.pending}<span
				class="text-on-ink-surface-variant italic">Nothing to show</span
			>{/if}</pre>
</section>
