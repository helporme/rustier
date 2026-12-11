<script lang="ts" module>
	import { ArrowUpRight, Check, Copy, Play } from '@lucide/svelte';
	import { slide } from 'svelte/transition';
	import { untrack } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import typescriptIcon from '#lib/assets/typescript.svg';
	import { Compilation } from '#lib/playground/compilation';
	import ExecutionOutput from '#lib/playground/execution-output.svelte';
	import { createShareUrl, slugify } from '#lib/playground/share';
</script>

<script lang="ts">
	let {
		source,
		filename = 'index.ts',
		transitionName
	}: {
		source: string;
		filename?: string;
		transitionName?: string;
	} = $props();
	const id = $props.id();
	const compilation = new Compilation();
	let code = $state(untrack(() => source));
	let copied = $state(false);
	let opening = $state(false);
	let message = $state('');
	const lines = $derived(source.split('\n').length);

	function run() {
		message = '';
		void compilation.run(code);
	}

	async function copy() {
		try {
			await navigator.clipboard.writeText(code);
			copied = true;
			message = 'Code copied';
		} catch {
			copied = false;
			message = 'Could not copy the code.';
		}
	}

	async function openPlayground() {
		opening = true;
		message = '';
		try {
			const url = await createShareUrl(
				new URL(resolve('/playground/[[slug]]', {}), location.href),
				{
					title: filename,
					typescript: code
				}
			);
			await goto(
				resolve(`/playground/[[slug]]?${new URL(url).searchParams}`, { slug: slugify(filename) })
			);
		} catch (error) {
			message = error instanceof Error ? error.message : 'Could not open the playground.';
		} finally {
			opening = false;
		}
	}
</script>

<figure
	aria-label={`Playground snippet: ${filename}`}
	class="min-w-0 overflow-hidden rounded-lg border border-ink-outline bg-ink-surface-bright"
	style:view-transition-name={transitionName}
>
	<div class="flex h-editor-tab-mobile min-w-0 items-stretch bg-ink-surface md:h-editor-tab">
		<div
			class="flex min-w-0 items-center gap-2 border-r border-ink-outline bg-ink-surface-bright px-3 font-code text-ui"
		>
			<img src={typescriptIcon} class="size-4 shrink-0" alt="" /><span class="truncate"
				>{filename}</span
			>
		</div>
		<div class="min-w-0 flex-1 border-b border-ink-outline"></div>
		<div class="flex shrink-0 items-center gap-1 border-b border-ink-outline px-1.5">
			<Button
				variant="ghost"
				size="icon"
				class="size-9 rounded-sm border-0 md:size-7"
				aria-label="Open in playground"
				title="Open in playground"
				disabled={opening}
				onclick={openPlayground}
			>
				<ArrowUpRight class="size-4" aria-hidden="true" />
			</Button>
			<Button
				variant="ghost"
				size="icon"
				class="size-9 rounded-sm border-0 md:size-7"
				aria-label="Copy snippet code"
				title="Copy snippet code"
				onclick={copy}
			>
				{#if copied}<Check class="size-4" aria-hidden="true" />{:else}<Copy
						class="size-4"
						aria-hidden="true"
					/>{/if}
			</Button>
			<Button
				variant="ghost"
				size="icon"
				class="size-9 rounded-sm border-0 md:size-7"
				aria-label="Run snippet"
				title="Run snippet"
				aria-controls={compilation.status === 'idle' ? undefined : id}
				disabled={compilation.pending}
				onclick={run}
			>
				<Play class="size-4 fill-current" aria-hidden="true" />
			</Button>
		</div>
	</div>
	<div
		class="min-h-16 min-w-0 overflow-hidden text-code pointer-fine:resize-y"
		style:height={`calc(${lines} * var(--text-code) * var(--text-code--line-height) + 2 * var(--spacing-code-editor-inset))`}
	>
		<CodeEditor
			bind:value={code}
			language="typescript"
			label={`${filename} editor`}
			enhanceOnFocus
			onchange={() => {
				copied = false;
				message = '';
			}}
		/>
	</div>
	{#if compilation.status !== 'idle'}
		<div
			{id}
			transition:slide={{ duration: prefersReducedMotion.current ? 0 : 160 }}
			class="border-t border-ink-outline bg-ink-surface"
		>
			<ExecutionOutput {compilation} embedded />
		</div>
	{/if}
	{#if message && !copied}<div class="border-t border-ink-outline px-3 py-1 text-ui">
			{message}
		</div>{/if}
	<span class="sr-only" role="status">{message}</span>
</figure>
