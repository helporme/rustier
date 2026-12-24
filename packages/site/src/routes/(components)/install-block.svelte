<script lang="ts" module>
	import { Terminal } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { highlight } from '#lib/ui/components/code-editor';
	import CopyButton from './copy-button.svelte';

	const managers = [
		{ name: 'pnpm', code: 'pnpm add -D rustier' },
		{ name: 'npm', code: 'npm install -D rustier' },
		{ name: 'yarn', code: 'yarn add -D rustier' },
		{ name: 'bun', code: 'bun add -d rustier' }
	];
</script>

<script lang="ts">
	let { config }: { config?: { file: string; code: string } } = $props();
	let selected = $state(0);
	const code = $derived(config?.code.trim() ?? managers[selected].code);
</script>

<div
	class="mt-6 cover-panel font-terminal text-sm lg:mt-7 lg:rounded-[1.125rem] lg:bg-editor-paper"
>
	<div
		class="flex items-center gap-1 px-2 py-0.5 max-lg:cover-panel-header sm:pl-3 lg:border-b lg:border-print/15"
	>
		{#if config}
			<span class="flex-1 px-1 py-2">{config.file}</span>
		{:else}
			<Terminal
				class="mr-1 size-4 shrink-0 rounded-[1px] bg-print/75 p-0.5 text-editor-paper max-[370px]:hidden"
				aria-hidden="true"
			/>
			<div class="flex flex-1 items-center" role="group" aria-label="Package manager">
				{#each managers as item, i (item.name)}
					<Button
						variant="ghost"
						aria-pressed={selected === i}
						onclick={() => (selected = i)}
						class="h-10 cursor-pointer rounded-lg border-0 px-1.5 font-terminal text-sm font-medium focus-visible:outline-print aria-pressed:bg-print/10 aria-pressed:text-key max-[350px]:px-1 sm:px-2 lg:h-8 [@media(scripting:none)]:hidden"
						>{item.name}</Button
					>
				{/each}
				<span class="hidden py-2 [@media(scripting:none)]:block">Install Rustier</span>
			</div>
		{/if}
		<div class="[@media(scripting:none)]:hidden">
			{#key code}<CopyButton value={code} label={config?.file ?? 'install command'} />{/key}
		</div>
	</div>
	{#if config}
		<pre class="overflow-x-auto p-4 font-terminal text-key"><code class="font-terminal"
				>{#each highlight(code, 'typescript') as token (token.from)}<span class={token.className}
						>{token.text}</span
					>{/each}</code
			></pre>
	{:else}
		{#each managers as item, i (item.name)}
			<pre
				class={[
					'overflow-x-auto p-4 font-terminal leading-tight text-key',
					selected !== i && 'hidden [@media(scripting:none)]:block'
				]}><code class="font-terminal">{item.code}</code></pre>
		{/each}
	{/if}
</div>
