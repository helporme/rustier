<script lang="ts">
	import { CodeEditor } from '#lib/ui/components/code-editor';
	import * as Tabs from '#lib/ui/components/tabs';
	import { SourceTabs } from '#lib/playground/source';
	import type { Playground } from '../playground.svelte';

	let { playground }: { playground: Playground } = $props();
</script>

{#key playground.selected}
	<section
		aria-label="Source workspace"
		class="flex h-full min-h-0 min-w-0 flex-col overflow-hidden bg-ink-surface-bright [view-transition-name:playground-source]"
	>
		<Tabs.Root
			value={playground.source.selectedFile}
			onValueChange={(file) =>
				(playground.source.selectedFile = file === 'playground.rs' ? file : 'index.ts')}
			class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden"
		>
			<SourceTabs
				hasRust={playground.source.rust !== undefined}
				onAddRust={playground.addRustFile}
			/>
			<Tabs.Content value="index.ts">
				{#if playground.source.selectedFile === 'index.ts'}
					<CodeEditor
						bind:value={playground.source.typescript}
						language="typescript"
						label="index.ts editor"
					/>
				{/if}
			</Tabs.Content>
			{#if playground.source.rust !== undefined}
				<Tabs.Content value="playground.rs">
					{#if playground.source.selectedFile === 'playground.rs'}
						<CodeEditor
							bind:value={playground.source.rust}
							language="rust"
							label="playground.rs editor"
						/>
					{/if}
				</Tabs.Content>
			{/if}
		</Tabs.Root>
	</section>
{/key}
