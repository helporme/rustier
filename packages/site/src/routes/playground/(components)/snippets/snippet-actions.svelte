<script lang="ts">
	import { CopyPlus, Ellipsis, Pencil, Trash2 } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { Input } from '#lib/ui/components/input';
	import * as Popover from '#lib/ui/components/popover';
	import { MAX_TITLE_LENGTH } from '#lib/playground/share';
	import type { Playground } from '../playground.svelte';
	import type { LocalSnippet } from './saved-snippets.svelte';
	import CopyLink from './copy-link.svelte';

	let {
		playground,
		item,
		ondone
	}: {
		playground: Playground;
		item: LocalSnippet;
		ondone: () => void;
	} = $props();
	let open = $state(false);
	let editing = $state.raw<LocalSnippet>();
	let title = $state('');

	function close() {
		open = false;
		ondone();
	}

	async function rename(event: SubmitEvent) {
		event.preventDefault();
		if (editing && (await playground.save({ ...editing, title }, editing))) close();
	}

	async function duplicate() {
		const title = `${item.title.slice(0, MAX_TITLE_LENGTH - 5)} copy`;
		if (await playground.save({ ...item, title }, 'duplicate')) close();
	}
</script>

<Popover.Root bind:open onOpenChange={() => (editing = undefined)}>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button {...props} variant="ghost" size="icon" aria-label={`Actions for ${item.title}`}>
				<Ellipsis class="size-4" />
			</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content
		side="right"
		align="start"
		aria-label={`Actions for ${item.title}`}
		class={['playground rounded-xl', editing ? 'w-64 p-3' : 'flex w-48 flex-col p-1']}
	>
		{#if editing}
			<form class="space-y-2" onsubmit={rename}>
				<Input
					aria-label="Title"
					bind:value={title}
					maxlength={MAX_TITLE_LENGTH}
					required
					{@attach (input: HTMLInputElement) => {
						input.select();
					}}
				/>
				<Button
					type="submit"
					class="w-full rounded-full border-0"
					disabled={!title.trim() || title.trim() === editing.title}
					loading={playground.saving}>Rename</Button
				>
			</form>
		{:else}
			<Button
				variant="ghost"
				class="justify-start px-3"
				onclick={() => {
					title = item.title;
					editing = item;
				}}
			>
				<Pencil class="size-4" /> Rename
			</Button>
			<Button
				variant="ghost"
				class="justify-start px-3"
				onclick={duplicate}
				loading={playground.saving}
			>
				<CopyPlus class="size-4" /> Duplicate
			</Button>
			<CopyLink menu source={item} oncopied={close} />
			<Button
				variant="ghost"
				class="justify-start px-3"
				onclick={() => {
					void playground.remove(item);
					close();
				}}
			>
				<Trash2 class="size-4" /> Remove
			</Button>
		{/if}
		{#if playground.saved.error}<p role="alert" class="p-2">{playground.saved.error}</p>{/if}
	</Popover.Content>
</Popover.Root>
