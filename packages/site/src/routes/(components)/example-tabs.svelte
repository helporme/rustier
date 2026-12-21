<script lang="ts">
	import type { Snippet } from 'svelte';
	import EditorTabs from './editor-tabs.svelte';
	import type { ExampleGroup } from './lessons.svelte';
	let { group, children }: { group?: ExampleGroup; children: Snippet } = $props();
</script>

{#if group}
	<EditorTabs
		label={group.label}
		names={[...group.lessons.keys()]}
		bind:selected={group.selected}
		placement="mt-6 lg:absolute lg:top-[calc(50%-50dvh+0.5rem)] lg:left-[calc(50%+3vw-var(--offset))] lg:z-10 lg:mt-0 lg:w-[41vw]"
	>
		{@render children()}
	</EditorTabs>
{:else}
	{@render children()}
{/if}
