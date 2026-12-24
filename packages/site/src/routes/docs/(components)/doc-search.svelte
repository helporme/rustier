<script lang="ts">
	import { resolve } from '$app/paths';
	import { Command, CommandPalette } from '#lib/ui/components/command-palette';
	import { onMount } from 'svelte';

	let open = $state(false);
	let query = $state('');
	let shortcut = $state('Ctrl K');
	onMount(() => {
		if (/Mac|iPhone|iPad/.test(navigator.platform)) shortcut = '⌘ K';
	});

	function keydown(event: KeyboardEvent) {
		if (
			(event.metaKey || event.ctrlKey) &&
			!event.altKey &&
			!event.shiftKey &&
			event.key.toLowerCase() === 'k' &&
			!event.isComposing
		) {
			event.preventDefault();
			if (!event.repeat) open = !open;
		}
	}
</script>

<svelte:window onkeydown={keydown} />
<CommandPalette
	label="Search documentation"
	bind:open
	bind:query
	shouldFilter={false}
	triggerClass="rounded-full border-print/20 bg-transparent font-normal text-print/75 hover:border-print sm:w-52 sm:justify-between sm:px-4 lg:w-64 [view-transition-name:rustier-header-search] [@media(scripting:none)]:hidden"
>
	{#snippet trigger()}
		<span class="mr-auto hidden sm:inline">Search docs</span><kbd
			class="hidden font-code text-ui sm:inline">{shortcut}</kbd
		>
	{/snippet}
	{#if open}
		{#await import('../search')}
			<p role="status" class="p-3">Loading topics…</p>
		{:then engine}
			{@const hits = engine.search(query)}
			{#each hits as hit (hit.id)}
				<Command.LinkItem
					value={hit.id}
					href="{resolve(hit.route)}{hit.fragment ?? ''}"
					onSelect={() => (open = false)}
				>
					<strong>{hit.title}</strong>
					{#if hit.context}<span class="text-sm text-on-ink-surface-variant">{hit.context}</span
						>{/if}
				</Command.LinkItem>
			{:else}
				<p role="status" class="p-3">No matching topics.</p>
			{/each}
		{:catch}
			<p role="status" class="p-3">
				Search could not load. Browse the topics in the sidebar instead.
			</p>
		{/await}
	{/if}
</CommandPalette>
