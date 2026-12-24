<script lang="ts" module>
	import type { CodeLanguage } from '#lib/ui/components/code-editor';
	import type { Analysis } from '#lib/playground/analysis';
	import { FileCode, Braces, Terminal, TriangleAlert, type Icon } from '@lucide/svelte';
	import rustIcon from '#lib/assets/rust.svg';

	const analysisTabs = [
		{ id: 'transformedJs', label: 'Transformed JS', language: 'typescript', icon: FileCode },
		{ id: 'rustGlue', label: 'Rust Glue', language: 'rust', icon: null },
		{ id: 'jsGlue', label: 'JS Glue', language: 'typescript', icon: Braces }
	] as const satisfies readonly {
		id: keyof Analysis;
		label: string;
		language: CodeLanguage;
		icon: typeof Icon | null;
	}[];
</script>

<script lang="ts">
	import * as Tabs from '#lib/ui/components/tabs';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import ExecutionOutput from '#lib/playground/execution-output.svelte';
	import type { BuildInput, Compilation } from '#lib/playground/compilation';
	import type { Analyzer } from '#lib/playground/analysis';
	import { Button } from '#lib/ui/components/button';

	let {
		compilation,
		analyzer,
		source,
		selected = $bindable('results')
	}: {
		compilation: Compilation;
		analyzer: Analyzer;
		source: BuildInput;
		selected: string;
	} = $props();
</script>

{#snippet status(message: string)}
	<p role="status" class="px-6 pt-3 pb-4 font-mono text-code text-on-ink-surface-variant italic">
		{message}
	</p>
{/snippet}

<section
	aria-label="Playground output"
	class="@container flex h-full min-h-0 min-w-0 flex-col overflow-hidden bg-ink-surface-bright [view-transition-name:playground-output]"
>
	<Tabs.Root bind:value={selected} class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
		<Tabs.List aria-label="Output tabs">
			<Tabs.Trigger value="results" title="Results">
				<Terminal class="size-4" aria-hidden="true" /><span>Results</span>
			</Tabs.Trigger>
			{#each analysisTabs as tab (tab.id)}
				<Tabs.Trigger value={tab.id} title={tab.label}>
					{#if tab.icon}
						<tab.icon class="size-4" aria-hidden="true" />
					{:else}
						<i
							aria-hidden="true"
							class="size-4 bg-current"
							style:mask={`url(${JSON.stringify(rustIcon)}) center / contain no-repeat`}
						></i>
					{/if}
					<span>{tab.label}</span>
				</Tabs.Trigger>
			{/each}
			<Tabs.Trigger value="diagnostics" title="Diagnostics">
				<TriangleAlert class="size-4" aria-hidden="true" /><span>Diagnostics</span>
			</Tabs.Trigger>
		</Tabs.List>
		{#if selected === 'results' && compilation.source && (compilation.source.typescript !== source.typescript || compilation.source.rust !== source.rust)}
			<p role="status" class="shrink-0 border-b border-ink-outline px-4 py-2 text-ui">
				Source changed. Run again to update these results.
			</p>
		{/if}
		<Tabs.Content value="results">
			{#if compilation.status === 'idle'}
				<p class="p-6 font-code text-code text-print/60">Run to see output here.</p>
			{:else}
				<ExecutionOutput {compilation} />
			{/if}
		</Tabs.Content>
		{#if selected !== 'results' && analyzer.error}
			<div role="alert" class="border-b border-ink-outline px-4 py-2 text-ui">
				<p>{analyzer.error}</p>
				<Button variant="outline" onclick={analyzer.restart}>Restart analysis</Button>
			</div>
		{/if}
		<Tabs.Content value="diagnostics">
			{#if selected === 'diagnostics'}
				{#if analyzer.pending}
					{@render status('Analyzing...')}
				{:else if analyzer.output?.diagnostics}
					<CodeEditor
						readonly
						value={analyzer.output.diagnostics}
						language="diagnostics"
						label="Analysis diagnostics"
					/>
				{:else if analyzer.output}
					{@render status('No analysis diagnostics.')}
				{/if}
			{/if}
		</Tabs.Content>
		{#each analysisTabs as tab (tab.id)}
			<Tabs.Content value={tab.id}>
				{#if selected === tab.id}
					{#if analyzer.output}
						<CodeEditor
							readonly
							value={analyzer.output[tab.id]}
							language={tab.language}
							label={`${tab.label} output`}
						/>
					{:else}
						{@render status(analyzer.pending ? 'Analyzing...' : 'Analysis unavailable.')}
					{/if}
				{/if}
			</Tabs.Content>
		{/each}
	</Tabs.Root>
</section>
