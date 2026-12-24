<script lang="ts">
	import { Check, ChevronDown, Plus } from '@lucide/svelte';
	import { resolve } from '$app/paths';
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
		class="flex min-h-10 min-w-0 flex-1 items-center gap-2 rounded-lg px-3 text-key outline-none hover:bg-print/5 focus-visible:bg-print/10 aria-[current=page]:bg-print/5 aria-[current=page]:font-medium"
	>
		{#if kind === 'new'}
			<Plus aria-hidden="true" class="size-4" />
		{/if}
		<span class="truncate">{name}</span>
		{#if selected}<Check aria-hidden="true" class="ml-auto size-4 shrink-0 text-signal" />{/if}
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
	<Popover.Trigger
		class="group mr-auto flex h-10 min-w-0 cursor-pointer items-center gap-1 rounded-lg px-1 text-sm font-medium hover:bg-print/5 focus-visible:outline-print aria-expanded:bg-print/5 sm:gap-2 sm:px-3 sm:text-base"
		title={playground.title}
		aria-label={`Example: ${playground.title}${playground.dirty ? ', unsaved changes' : ''}`}
	>
		{#if playground.dirty}
			<span aria-hidden="true" class="size-1.5 shrink-0 rounded-full bg-signal"></span>
		{/if}
		<span class="truncate">{playground.title}</span>
		<ChevronDown
			aria-hidden="true"
			class="size-4 shrink-0 text-print/65 group-aria-expanded:rotate-180"
		/>
	</Popover.Trigger>
	<Popover.Content
		aria-label="Examples"
		collisionPadding={8}
		class="playground w-72 rounded-2xl bg-paper p-2 text-key shadow-lg shadow-key/10"
	>
		<nav
			aria-label="Playground examples"
			class="max-h-[65dvh] [&_h2]:px-3 [&_h2]:py-2 [&_h2]:text-xs [&_h2]:font-medium [&_h2]:text-print/65"
		>
			<section aria-label="My snippets">
				{@render link('New snippet', blank, 'new')}
				{#if playground.saved.entries.length}<h2>My snippets</h2>{/if}
				{#each playground.saved.entries as item (item.id)}
					<div class="flex items-center gap-1">
						{@render link(item.title, item.id, 'local')}
						<SnippetActions {playground} {item} ondone={() => (open = false)} />
					</div>
				{/each}
			</section>
			{#if drafts.length}
				<section aria-label="Unsaved drafts">
					<h2>Unsaved drafts</h2>
					{#each drafts as item (item.id)}
						{@render link(item.title, item.id, 'blank')}
					{/each}
				</section>
			{/if}
			{#each exampleGroups as group (group.topic)}
				<section aria-label={group.topic} class="mt-2 border-t border-ink-outline">
					<h2>{group.topic}</h2>
					{#each group.examples as example (example.id)}
						{@render link(example.name, example.id, 'example')}
					{/each}
				</section>
			{/each}
			{#if playground.saved.error}<p role="alert" class="p-3">{playground.saved.error}</p>{/if}
		</nav>
	</Popover.Content>
</Popover.Root>
