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
	triggerClass="sm:w-44 sm:justify-between lg:w-72 [view-transition-name:rustier-header-search]"
>
	{#snippet trigger()}
		<span class="mr-auto hidden sm:inline">Search docs</span><kbd
			class="hidden rounded border border-ink-outline px-1 font-code text-ui text-on-ink-surface-variant sm:inline"
			>{shortcut}</kbd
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
