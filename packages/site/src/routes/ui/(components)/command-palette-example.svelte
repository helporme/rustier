<script lang="ts">
	import { Command, CommandPalette } from '#lib/ui/components/command-palette';
	let open = $state(false);
	let result = $state('');
</script>

<section aria-labelledby="palette-heading" class="space-y-4">
	<h2 id="palette-heading" class="font-brand text-2xl">Command palette</h2>
	<CommandPalette label="Choose a topic" bind:open>
		{#snippet trigger()}Choose a topic{/snippet}
		{#each ['Tutorials', 'How-to guides', 'Reference', 'Explanation'] as topic (topic)}
			<Command.Item
				value={topic}
				onSelect={() => {
					result = topic;
					open = false;
				}}>{topic}</Command.Item
			>
		{/each}
		<Command.Empty class="p-3">No matching topics.</Command.Empty>
	</CommandPalette>
	<p role="status">{result ? `Selected: ${result}` : 'Type to filter, then select a topic.'}</p>
</section>
