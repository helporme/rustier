<script lang="ts">
	import { Check, ChevronDown, Plus } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/ui/components/button';
	import * as Popover from '#lib/ui/components/popover';
	import { exampleGroups } from './examples';
	import type { Playground } from '../playground.svelte';
	import { newId } from '../snippets/saved-snippets.svelte';
	import SnippetActions from '../snippets/snippet-actions.svelte';

	let { playground }: { playground: Playground } = $props();
	let open = $state(false);
	let blank = $state('');
	let drafts = $state.raw<{ id: string; title: string }[]>([]);
</script>

{#snippet link(name: string, id: string, kind: 'local' | 'blank' | 'example' | 'new')}
	{@const selected =
		kind !== 'new' && playground.selected === (kind === 'example' ? id : `${kind}:${id}`)}
	<a
		href={kind !== 'example'
			? resolve(
					`/playground/[[slug]]?${kind === 'new' ? 'blank' : kind}=${encodeURIComponent(id)}`,
					{}
				)
			: resolve('/playground/[[slug]]', { slug: id })}
		title={name}
		onclick={() => (open = false)}
		aria-current={selected ? 'page' : undefined}
		class="relative flex min-h-9 min-w-0 flex-1 items-center rounded-md py-1.5 pr-3 pl-8 outline-none hover:bg-rust-surface-dim hover:text-rust focus-visible:bg-rust-surface-dim focus-visible:text-rust aria-[current=page]:font-bold aria-[current=page]:text-rust"
	>
		{#if kind === 'new'}
			<Plus aria-hidden="true" class="absolute left-2 size-4" />
		{:else if selected}
			<Check aria-hidden="true" class="absolute left-2 size-3" />
		{/if}
		<span class="truncate">{name}</span>
	</a>
{/snippet}

<Popover.Root
	bind:open
	onOpenChange={(next) => {
		if (next) {
			blank = newId();
			drafts = playground.drafts.blanks();
		}
	}}
>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="outline"
				class="h-10 w-56 max-w-full min-w-0 shrink justify-between rounded-sm bg-ink-surface-bright px-2 sm:px-3.5"
				title={playground.title}
				aria-label={`Example: ${playground.title}${playground.dirty ? ', unsaved changes' : ''}`}
			>
				<span class="truncate">{playground.title}</span>
				<ChevronDown aria-hidden="true" class="size-4 shrink-0" />
			</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content aria-label="Examples" class="p-1">
		<nav aria-label="Playground examples" class="max-h-[60dvh]">
			<section aria-label="My snippets">
				<h2 class="px-3 pt-2 pb-1 font-bold text-on-ink-surface-variant">My snippets</h2>
				{#each playground.saved.entries as item (item.id)}
					<div class="flex items-center gap-1">
						{@render link(item.title, item.id, 'local')}
						<SnippetActions {playground} {item} ondone={() => (open = false)} />
					</div>
				{/each}
				{@render link('New snippet', blank, 'new')}
			</section>
			{#if drafts.length}
				<section aria-label="Unsaved drafts">
					<h2 class="px-3 pt-2 pb-1 font-bold text-on-ink-surface-variant">Unsaved drafts</h2>
					{#each drafts as item (item.id)}
						{@render link(item.title, item.id, 'blank')}
					{/each}
				</section>
			{/if}
			{#each exampleGroups as group (group.topic)}
				<section aria-label={group.topic} class="mt-2 border-t border-ink-outline">
					<h2 class="px-3 pt-2 pb-1 font-bold text-on-ink-surface-variant">{group.topic}</h2>
					{#each group.examples as example (example.id)}
						{@render link(example.name, example.id, 'example')}
					{/each}
				</section>
			{/each}
			{#if playground.saved.error}<p role="alert" class="p-3">{playground.saved.error}</p>{/if}
		</nav>
	</Popover.Content>
</Popover.Root>
