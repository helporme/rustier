<script lang="ts">
	import { MediaQuery } from 'svelte/reactivity';
	import * as Resizable from '#lib/ui/components/resizable';
	import TerminalHandle from '../terminal/terminal-handle.svelte';
	import { MAX_TERMINAL_SIZE } from '../terminal/terminal.svelte';
	import EditorWorkspace from './editor-workspace.svelte';
	import OutputPane from './output-pane.svelte';
	import type { Playground } from '../playground.svelte';

	let { playground }: { playground: Playground } = $props();
	const desktop = new MediaQuery('(min-width: 48rem)', true);
	const snap = new Resizable.CenterSnap();
	const id = $props.id();
	const terminal = $derived(playground.terminal);
	const transition = $derived(
		!desktop.current &&
			!terminal.dragging &&
			'motion-safe:transition-[flex-grow] motion-safe:duration-200 motion-safe:ease-out'
	);
</script>

{#snippet output()}
	<OutputPane
		compilation={playground.compilation}
		analyzer={playground.analyzer}
		source={playground.source}
		bind:selected={playground.outputTab}
	/>
{/snippet}

<!-- CSS lays out the server-rendered split as a collapsed terminal on narrow screens.
     Reinitialize PaneForge when the resize axis changes. -->
<div bind:clientHeight={terminal.groupHeight} class="h-full min-h-0 overflow-hidden">
	{#key desktop.current}
		<Resizable.PaneGroup
			direction={desktop.current ? 'horizontal' : 'vertical'}
			class="max-md:flex-col!"
			bind:ref={snap.group}
			onLayoutChange={desktop.current ? snap.onLayoutChange : undefined}
			keyboardResizeBy={5}
		>
			<Resizable.Pane
				bind:this={snap.pane}
				defaultSize={desktop.current ? 50 : 100}
				minSize={20}
				class={['min-h-0 min-w-0', transition]}
			>
				<EditorWorkspace {playground} />
			</Resizable.Pane>
			<TerminalHandle {terminal} controls={id} />
			{#if desktop.current}
				<Resizable.Handle
					class="w-0 before:absolute before:inset-y-0 before:w-px before:bg-ink-outline hover:before:bg-signal focus-visible:before:bg-signal data-[active=pointer]:before:bg-signal max-md:hidden"
					aria-label="Resize output pane"
					aria-orientation="vertical"
				/>
				<Resizable.Pane defaultSize={50} minSize={20} class="min-h-0 min-w-0 max-md:hidden">
					<div {id} class="h-full">{@render output()}</div>
				</Resizable.Pane>
			{:else}
				<Resizable.Pane
					bind:this={terminal.pane}
					bind:ref={terminal.element}
					defaultSize={0}
					minSize={terminal.minSize}
					maxSize={MAX_TERMINAL_SIZE}
					collapsible
					collapsedSize={0}
					onResize={terminal.onResize}
					class={['min-h-0', transition]}
				>
					<div {id} class="h-full" inert={!terminal.visible}>
						{#if terminal.visible}
							{@render output()}
						{/if}
					</div>
				</Resizable.Pane>
			{/if}
		</Resizable.PaneGroup>
	{/key}
</div>
