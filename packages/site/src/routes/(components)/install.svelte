<script lang="ts" module>
	import EditorTabs from './editor-tabs.svelte';
	import CopyButton from './copy-button.svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import { ViteIcon, TsdownIcon } from '#lib/ui/components/icons';
	import { Terminal } from '@lucide/svelte';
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
	let { active }: { active: boolean } = $props();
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
	class="flex snap-start flex-col justify-center max-lg:border-t max-lg:border-print/15 lg:col-start-1 lg:row-start-3 lg:min-h-dvh"
>
	<div
		class="@container mx-auto flex w-[calc(100%-5rem)] max-w-[34rem] flex-col justify-center py-16 lg:ml-0 lg:w-full"
	>
		<h2
			id="install-title"
			class="font-display text-[min(16.8cqw,clamp(3.1rem,6.45vw,7rem))] leading-[.94] font-semibold tracking-[-.035em] whitespace-nowrap"
		>
			Getting started
		</h2>
		<p class="mt-6 max-w-[21em] text-intro text-pretty">
			Install Rustier as a development dependency, then add the plugin to your bundler.
		</p>
		<div
			class="mt-7 rounded-[1.125rem] border border-print/20 bg-editor-paper font-terminal text-sm text-print/75 [&_button]:font-terminal [&_code]:font-terminal"
		>
			<div class="flex items-center gap-1 border-b border-print/15 px-2 py-0.5 sm:pl-3">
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
							class="h-8 cursor-pointer rounded-lg px-1.5 text-sm font-medium focus-visible:outline-print aria-pressed:border-print/20 aria-pressed:bg-paper aria-pressed:text-key max-[370px]:px-1 max-[370px]:text-xs sm:px-2"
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
					class="h-9 cursor-pointer rounded-xl border-0 px-4 font-grotesk text-base font-medium focus-visible:outline-print aria-pressed:bg-paper aria-pressed:text-key"
				>
					<item.icon class="size-5" />{item.name}
				</Button>
			{/each}
		</div>
	</div>
</section>
<div
	class={[
		'min-w-0 lg:sticky lg:top-0 lg:col-start-2 lg:row-span-3 lg:row-start-1 lg:h-dvh',
		!active && 'lg:hidden'
	]}
>
	<div
		class="flex min-w-0 flex-col bg-editor-paper px-3 pb-4 lg:ml-[calc(50%-min(19.32vw,19.78rem))] lg:h-full lg:w-[50vw] lg:pl-[.6vw]"
	>
		<EditorTabs
			label="Bundler configuration"
			names={bundlers.map((item) => item.file)}
			bind:selected
			placement="h-[4.5rem] pt-2 lg:ml-[2.4vw] lg:w-[41vw]"
		>
			<div
				style:--text-code="var(--config-size)"
				style:--text-code--line-height="1.55"
				class="terminal-screen h-64 min-h-0 text-code [--config-size:clamp(.85rem,3.55vw,1.05rem)] lg:flex-1 lg:[--config-size:clamp(1rem,min(1.58vw,3dvh),1.85rem)]"
			>
				<CodeEditor
					label={selected + ' editor'}
					bind:value={configs[selected]}
					language="typescript"
					enhancement="none"
					class="lg:[&_[data-line-numbers]]:w-[1.5vw] lg:[&_[data-line-numbers]]:pr-0 lg:[&_pre]:pl-[2.4vw]! lg:[&_textarea]:pl-[2.4vw]!"
				/>
			</div>
			<div class="self-end">{@render copy(configs[selected], selected)}</div>
		</EditorTabs>
	</div>
</div>
