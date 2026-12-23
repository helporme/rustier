<script lang="ts" module>
	import EditorTabs from './editor-tabs.svelte';
	import CopyButton from './copy-button.svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import { ViteIcon, TsdownIcon } from '#lib/ui/components/icons';
	import { ArrowUpRight, Terminal } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import type { Snippet } from 'svelte';
	import { linkClass } from './cover-links';
	const managers = [
		{ name: 'pnpm', command: 'pnpm add -D rustier' },
		{ name: 'npm', command: 'npm install -D rustier' },
		{ name: 'yarn', command: 'yarn add -D rustier' },
		{ name: 'bun', command: 'bun add -d rustier' }
	];
	const bundlers = [
		{ name: 'Vite', icon: ViteIcon, file: 'vite.config.ts' },
		{ name: 'tsdown', icon: TsdownIcon, file: 'tsdown.config.ts' }
	];
	const vite = `import { defineConfig } from 'vite'
import rustier from 'rustier/vite'

export default defineConfig({
  plugins: [rustier()]
})`;
	const tsdown = `import { defineConfig } from 'tsdown'
import rustier from 'rustier/tsdown'

export default defineConfig({
  entry: ['src/index.ts'],
  format: 'esm',
  plugins: [rustier()]
})`;
</script>

<script lang="ts">
	let { desktop, children }: { desktop: boolean; children: Snippet<[Snippet]> } = $props();
	let manager = $state.raw(managers[0]);
	let selected = $state(bundlers[0].file);
	const configs = $state<Record<string, string>>({
		'vite.config.ts': vite,
		'tsdown.config.ts': tsdown
	});
</script>

{#snippet copy(value: string, label: string)}
	{#key value}<CopyButton {value} {label} />{/key}
{/snippet}

<section
	id="install"
	data-lesson
	aria-labelledby="install-title"
	class="flex flex-col justify-center lg:col-start-1 lg:row-start-4 lg:min-h-dvh lg:snap-start"
>
	<div
		class="@container mx-auto flex w-[calc(100%-3rem)] max-w-[34rem] flex-col justify-center pt-12 pb-6 lg:ml-0 lg:w-full lg:py-16"
	>
		<h2 id="install-title" class="cover-heading">Getting started</h2>
		<p class="mt-6 text-intro text-pretty lg:max-w-[21em]">
			Install Rustier as a development dependency, then add the plugin to your bundler.
		</p>
		<div
			class="mt-6 cover-panel font-terminal text-sm lg:mt-7 lg:rounded-[1.125rem] lg:bg-editor-paper [&_button]:font-terminal [&_code]:font-terminal"
		>
			<div
				class="flex items-center gap-1 px-2 py-0.5 max-lg:cover-panel-header sm:pl-3 lg:border-b lg:border-print/15"
			>
				<Terminal
					class="mr-1 size-4 shrink-0 rounded-[1px] bg-print/75 p-0.5 text-editor-paper max-[370px]:hidden"
					aria-hidden="true"
				/>
				<div class="flex flex-1 items-center" role="group" aria-label="Package manager">
					{#each managers as item (item.name)}
						<Button
							variant="ghost"
							aria-pressed={manager === item}
							onclick={() => (manager = item)}
							class="h-10 cursor-pointer rounded-lg border-0 px-1.5 text-sm font-medium focus-visible:outline-print aria-pressed:bg-print/10 aria-pressed:text-key max-[350px]:px-1 sm:px-2 lg:h-8"
							>{item.name}</Button
						>
					{/each}
				</div>
				{@render copy(manager.command, 'install command')}
			</div>
			<pre class="overflow-x-auto px-4 py-4 leading-tight text-key"><code>{manager.command}</code
				></pre>
		</div>
		<div
			class="mt-6 inline-flex self-start rounded-[1.125rem] border border-print/20 bg-editor-paper p-1 text-print/75"
			role="group"
			aria-label="Bundler"
		>
			{#each bundlers as item (item.file)}
				<Button
					variant="ghost"
					aria-pressed={selected === item.file}
					onclick={() => (selected = item.file)}
					class="h-10 cursor-pointer rounded-xl border-0 px-4 font-grotesk text-base font-medium focus-visible:outline-print aria-pressed:bg-paper aria-pressed:text-key lg:h-9"
				>
					<item.icon class="size-5" />{item.name}
				</Button>
			{/each}
		</div>
		<Button
			variant="ghost"
			href={resolve('/docs/how-to')}
			class={[linkClass, 'mt-10 self-start bg-key text-paper hover:bg-key/85']}
		>
			Setup & Distribution <ArrowUpRight class="size-[1.25em]" aria-hidden="true" />
		</Button>
	</div>
</section>
{#snippet config()}
	<EditorTabs
		label="Bundler configuration"
		names={bundlers.map((item) => item.file)}
		bind:selected
		placement="mb-4 shrink-0 overflow-hidden lg:mb-0 lg:ml-[2.4vw] lg:h-[calc(4.5rem*var(--gutter))] lg:w-[41vw] lg:opacity-(--reveal)"
	>
		<div class="h-56 min-h-0 max-[390px]:h-64 lg:flex-1">
			<CodeEditor
				label={selected + ' editor'}
				bind:value={configs[selected]}
				language="typescript"
				enhancement="none"
				class="lg:[&_:is(pre,textarea)]:pl-[calc(2.4vw*var(--gutter))]! lg:[&_[data-line-numbers]]:w-[1.5vw] lg:[&_[data-line-numbers]]:pr-0 lg:[&_[data-line-numbers]]:opacity-(--reveal)"
			/>
		</div>
		<div class="self-end max-lg:mr-2 max-lg:mb-2 lg:opacity-(--reveal)">
			{@render copy(configs[selected], selected)}
		</div>
	</EditorTabs>
{/snippet}
{#if !desktop}
	<div
		class="terminal-screen mx-auto mb-12 flex w-[calc(100%-3rem)] max-w-[34rem] flex-col cover-panel text-code lg:hidden"
		style:--text-code="var(--text-base)"
		style:--text-code--line-height="1.55"
	>
		{@render config()}
	</div>
{/if}
{@render children(config)}
