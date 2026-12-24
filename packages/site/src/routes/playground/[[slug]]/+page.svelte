<script lang="ts">
	import '../playground.css';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Toolbar from '../(components)/toolbar.svelte';
	import PlaygroundWorkspace from '../(components)/editors/playground-workspace.svelte';
	import { Playground } from '../(components)/playground.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const playground = new Playground(
		() => data.selection,
		(id) =>
			goto(resolve(`/playground/[[slug]]?local=${id}`, {}), { reset: false, state: page.state })
	);
</script>

<svelte:head>
	<title>{playground.dirty ? '• ' : ''}{playground.title} — Rustier playground</title>
	<meta
		name="description"
		content="Explore inline Rust in TypeScript with the Rustier playground."
	/>
</svelte:head>

<div
	class="playground flex h-dvh min-h-0 flex-col overflow-hidden bg-paper font-grotesk text-print selection:bg-signal selection:text-key"
>
	<Toolbar {playground} />
	{#if playground.draftError || playground.saved.error}
		<p role="alert" class="border-b border-ink-outline px-6 py-2 text-ui">
			{playground.saved.error || playground.draftError}
		</p>
	{/if}
	{#if data.shareError}
		<p role="alert" class="border-b border-ink-outline px-6 py-2 text-ui">{data.shareError}</p>
	{/if}
	<main
		aria-label="Playground editors"
		class="min-h-0 flex-1 overflow-hidden border-t border-print/15 max-sm:[--text-code:0.875rem] max-sm:[--text-line-number--line-height:1.3125rem]"
	>
		<PlaygroundWorkspace {playground} />
	</main>
</div>
