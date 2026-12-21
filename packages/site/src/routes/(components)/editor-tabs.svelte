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
			class="h-11 items-center gap-1 bg-transparent after:hidden md:h-11"
		>
			{#each names as name (name)}
				<Tabs.Trigger
					value={name}
					aria-label={name}
					class="h-9 cursor-pointer rounded-lg border border-transparent bg-transparent px-3 font-terminal text-sm font-normal text-print/75 hover:bg-transparent hover:text-key focus-visible:outline-print data-[state=active]:border-print/20! data-[state=active]:bg-print/10 data-[state=active]:font-bold data-[state=active]:text-key"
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
		<Tabs.Content value={name} class="contents"
			>{#if selected === name}{@render children()}{/if}</Tabs.Content
		>
	{/each}
</Tabs.Root>
