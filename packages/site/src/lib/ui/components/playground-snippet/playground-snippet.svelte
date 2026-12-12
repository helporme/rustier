<script lang="ts" module>
	import { ArrowUpRight, Check, Copy, Play } from '@lucide/svelte';
	import { slide } from 'svelte/transition';
	import { untrack } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import * as Tabs from '#lib/ui/components/tabs';
	import { SourceTabs } from '#lib/playground/source';
	import { Compilation } from '#lib/playground/compilation';
	import ExecutionOutput from '#lib/playground/execution-output.svelte';
	import { createShareUrl, slugify, type PlaygroundFile } from '#lib/playground/share';
</script>

<script lang="ts">
	let {
		source,
		rust,
		filename = 'index.ts',
		initialFile = 'index.ts',
		transitionName
	}: {
		source: string;
		rust?: string;
		filename?: string;
		initialFile?: PlaygroundFile;
		transitionName?: string;
	} = $props();
	const id = $props.id();
	const compilation = new Compilation();
	let code = $state(untrack(() => source));
	let rustCode = $state(untrack(() => rust));
	let selected = $state<PlaygroundFile>(
		untrack(() => (rust === undefined ? 'index.ts' : initialFile))
	);
	let copied = $state(false);
	let opening = $state(false);
	let message = $state('');
	const lines = $derived((selected === 'playground.rs' ? (rust ?? '') : source).split('\n').length);

	function resetMessage() {
		copied = false;
		message = '';
	}

	function run() {
		message = '';
		void compilation.run({ typescript: code, rust: rustCode });
	}

	async function copy() {
		try {
			await navigator.clipboard.writeText(selected === 'playground.rs' ? (rustCode ?? '') : code);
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
					typescript: code,
					rust: rustCode,
					initialFile: selected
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
	class="min-w-0 overflow-hidden rounded-lg border border-ink-outline bg-ink-surface-bright max-sm:[--spacing-code-editor-inset:0.75rem] max-sm:[--text-code:clamp(0.75rem,calc(4.5vw-0.15rem),0.875rem)]"
	style:view-transition-name={transitionName}
>
	<Tabs.Root
		value={selected}
		onValueChange={(file) => {
			selected = file === 'playground.rs' ? file : 'index.ts';
			resetMessage();
		}}
	>
		<SourceTabs {filename} hasRust={rustCode !== undefined}>
			{#snippet actions()}
				<Button
					variant="ghost"
					size="icon"
					class="size-8 rounded-sm border-0"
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
					class="size-8 rounded-sm border-0"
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
					class="size-8 rounded-sm border-0"
					aria-label="Run snippet"
					title="Run snippet"
					aria-controls={compilation.status === 'idle' ? undefined : id}
					loading={compilation.pending}
					onclick={run}
				>
					{#if !compilation.pending}<Play
							class="size-3.5 fill-current text-rust"
							aria-hidden="true"
						/>{/if}
				</Button>
			{/snippet}
		</SourceTabs>
		<div
			class="min-h-16 min-w-0 overflow-hidden text-code pointer-fine:resize-y"
			style:height={`calc(${lines} * var(--text-code) * var(--text-code--line-height) + 2 * var(--spacing-code-editor-inset))`}
		>
			<Tabs.Content value="index.ts" class="h-full">
				<CodeEditor
					bind:value={code}
					language="typescript"
					label={`${filename} editor`}
					enhanceOnFocus
					onchange={resetMessage}
				/>
			</Tabs.Content>
			{#if rustCode !== undefined}
				<Tabs.Content value="playground.rs" class="h-full">
					<CodeEditor
						bind:value={rustCode}
						language="rust"
						label="playground.rs editor"
						enhanceOnFocus
						onchange={resetMessage}
					/>
				</Tabs.Content>
			{/if}
		</div>
	</Tabs.Root>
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
