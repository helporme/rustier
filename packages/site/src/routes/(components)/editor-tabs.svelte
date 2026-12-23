<script lang="ts">
	import type { Snippet } from 'svelte';
	import * as Tabs from '#lib/ui/components/tabs';
	let {
		selected = $bindable(),
		names,
		label,
		placement,
		children
	}: {
		selected: string;
		names: string[];
		label: string;
		placement: string;
		children: Snippet;
	} = $props();
</script>

<Tabs.Root bind:value={selected} class="contents">
	<div class="@container/tabs {placement}">
		<Tabs.List
			aria-label={label}
			class="items-center gap-1 after:hidden max-lg:h-auto max-lg:cover-panel-header max-lg:px-2 max-lg:py-1 lg:h-11 lg:bg-transparent"
		>
			{#each names as name (name)}
				<Tabs.Trigger
					value={name}
					aria-label={name}
					class="h-10 cursor-pointer rounded-lg border-0 bg-transparent px-2 font-terminal text-sm font-medium text-print/75 hover:bg-transparent hover:text-key focus-visible:outline-print data-[state=active]:bg-print/10 data-[state=active]:text-key max-[365px]:px-1.5 lg:h-9 lg:border lg:border-transparent lg:px-3 lg:font-normal lg:data-[state=active]:border-print/20!"
				>
					{#if name !== selected && name.endsWith('.config.ts')}
						<span class="@min-[26rem]/tabs:hidden">{name.split('.')[0]}</span>
						<span class="hidden @min-[26rem]/tabs:inline">{name}</span>
					{:else}{name}{/if}
				</Tabs.Trigger>
			{/each}
		</Tabs.List>
	</div>
	{#each names as name (name)}
		<Tabs.Content
			value={name}
			class="contents max-lg:[&_[data-line-numbers]]:hidden max-lg:[&_[data-slot=code-editor]]:bg-transparent max-lg:[&_[data-slot=code-editor]]:text-key max-lg:[&_[data-slot=code-editor]_:is(pre,textarea)]:px-4! max-lg:[&_[data-slot=code-editor]_:is(pre,textarea)]:wrap-anywhere! max-lg:[&_[data-slot=code-editor]_:is(pre,textarea)]:whitespace-pre-wrap!"
			>{#if selected === name}{@render children()}{/if}</Tabs.Content
		>
	{/each}
</Tabs.Root>
