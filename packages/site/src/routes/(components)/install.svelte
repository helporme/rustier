<script lang="ts" module>
	import EditorTabs from './editor-tabs.svelte';
	import CopyButton from './copy-button.svelte';
	import { Button } from '#lib/ui/components/button';
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import InstallBlock from './install-block.svelte';
	import { bundlers } from './bundlers';
	import { ArrowUpRight } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import type { Snippet } from 'svelte';
	import { linkClass, switchGroup, switchOption } from './cover-links';
</script>

<script lang="ts">
	let { desktop, children }: { desktop: boolean; children: Snippet<[Snippet]> } = $props();
	let selected = $state(bundlers[0].file);
	const configs = $state(Object.fromEntries(bundlers.map(({ file, code }) => [file, code])));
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
		<h2 id="install-title" class="cover-heading">Quick start</h2>
		<p class="mt-6 text-intro text-pretty lg:max-w-[21em]">
			Install Rustier as a development dependency, then add the plugin to your bundler.
		</p>
		<InstallBlock />
		<div class={[switchGroup, 'mt-6 self-start']} role="group" aria-label="Bundler">
			{#each bundlers as item (item.file)}
				<Button
					variant="ghost"
					aria-pressed={selected === item.file}
					onclick={() => (selected = item.file)}
					class={switchOption}
				>
					<item.icon class="size-5" />{item.name}
				</Button>
			{/each}
		</div>
		<Button
			variant="ghost"
			href={resolve('/docs/quick-start')}
			class={[linkClass, 'mt-10 self-start bg-key text-paper hover:bg-key/85']}
		>
			Quick start <ArrowUpRight class="size-[1.25em]" aria-hidden="true" />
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
		class="terminal-screen initial-editor lg:row-start-4"
		style:--expanded-code="var(--config-code)"
	>
		{@render config()}
	</div>
{/if}
{@render children(config)}
