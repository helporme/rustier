<script lang="ts" module>
	import { Play, Copy, Check, ArrowUpRight } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import ExecutionOutput from '#lib/playground/execution-output.svelte';
	import type { Lesson } from './lessons.svelte';
</script>

<script lang="ts">
	let { lesson }: { lesson: Lesson } = $props();
	const actions = $derived(lesson.actions);
	const compilation = $derived(actions.compilation);
</script>

<figure
	class="terminal-screen bg-white/40 mt-7 min-w-0 rounded-2xl border border-print/20 p-3 [--color-ink-surface-bright:transparent] [--color-on-ink-surface:var(--color-key)]"
>
	<div
		style:height={Math.min(28, Math.max(16, lesson.code.split('\n').length * 1.5)) + 'em'}
		class="text-code [--spacing-code-editor-inset:0px] [--text-code:clamp(.77rem,3.55vw,1.05rem)]"
	>
		<CodeEditor
			label={`${lesson.filename} editor`}
			language={lesson.driver ? 'rust' : 'typescript'}
			bind:value={lesson.code}
			enhancement="none"
			onchange={actions.resetMessage}
			class="[&_[data-line-numbers]]:hidden [&_pre]:px-0! [&_textarea]:px-0!"
		/>
	</div>
	{#if compilation.status !== 'idle'}
		<div class="max-h-44 overflow-auto border-t border-print/15">
			<ExecutionOutput {compilation} />
		</div>
	{/if}
	<div class="flex items-center gap-1 border-t border-print/15 pt-3">
		<Button
			variant="ghost"
			onclick={actions.run}
			loading={compilation.pending}
			class="mr-auto rounded-full border-0 bg-signal px-5 text-key hover:bg-signal"
			>{#if !compilation.pending}<Play class="size-3 fill-current" />{/if}Run</Button
		>
		<span role="status" class="sr-only">{actions.message}</span>
		<Button variant="ghost" size="icon" onclick={actions.copy} aria-label="Copy snippet code"
			>{#if actions.copied}<Check />{:else}<Copy />{/if}</Button
		>
		<Button
			variant="ghost"
			size="icon"
			onclick={actions.openPlayground}
			aria-label="Open in playground"><ArrowUpRight /></Button
		>
	</div>
</figure>
