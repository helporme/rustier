<script lang="ts" module>
	type Mode = 'new' | 'update' | 'rename' | 'copy';
</script>

<script lang="ts">
	import { Bookmark, Pencil, RotateCcw, Save, Trash2 } from '@lucide/svelte';
	import { onMount, tick } from 'svelte';
	import { Button } from '#lib/ui/components/button';
	import { Input } from '#lib/ui/components/input';
	import * as Popover from '#lib/ui/components/popover';
	import { MAX_TITLE_LENGTH } from '#lib/playground/share';
	import type { Playground } from '../playground.svelte';
	import CopyLink from './copy-link.svelte';
	import RelativeTime from './relative-time.svelte';

	let { playground }: { playground: Playground } = $props();
	const id = $props.id();
	let open = $state(false);
	let mode = $state<Mode>('new');
	let title = $state('');
	let mac = $state(false);
	let saveButton = $state<HTMLElement | null>(null);
	let returnToEditor = false;
	const local = $derived(playground.local);
	const disabled = $derived(
		!title.trim() ||
			(mode === 'update' && !playground.dirty) ||
			(mode === 'rename' && title.trim() === local?.title)
	);
	const label = $derived(
		mode === 'rename'
			? 'Rename'
			: mode === 'update'
				? 'Save changes'
				: playground.stale
					? 'Save copy'
					: 'Save'
	);
	onMount(() => {
		mac = /Mac|iPhone|iPad/.test(navigator.platform);
	});

	function prepare(next: Mode) {
		mode = next;
		title = playground.title;
		playground.saved.error = '';
		returnToEditor = false;
	}

	function close() {
		returnToEditor = true;
		open = false;
	}

	async function save(keyboard = false) {
		if (disabled || playground.saving) return;
		const before = mode === 'update' || mode === 'rename' ? local : undefined;
		const source = mode === 'rename' && before ? before : playground.snapshot;
		const animate = keyboard && mode === 'update';
		if (await playground.save({ ...source, title }, before)) {
			if (animate && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
				saveButton?.animate(
					[
						{ transform: 'scale(1)', opacity: 1 },
						{ transform: 'scale(.75)', opacity: 1 },
						{ transform: 'scale(1.2)', opacity: 1 },
						{ transform: 'scale(1)' }
					],
					{ duration: 360, easing: 'ease-out' }
				);
			}
			if (open) close();
		}
	}

	function quickSave(keyboard: boolean) {
		if (playground.stale) {
			prepare('copy');
			open = true;
			return;
		}
		prepare('update');
		void save(keyboard);
	}

	function shortcut(event: KeyboardEvent) {
		if (!(event.metaKey || event.ctrlKey) || event.altKey || event.key.toLowerCase() !== 's')
			return;
		event.preventDefault();
		if (event.repeat || playground.saving) return;
		if (event.shiftKey) {
			prepare('copy');
			open = true;
		} else if (open) {
			void save(true);
		} else if (local) {
			quickSave(true);
		} else {
			prepare('new');
			open = true;
		}
	}
</script>

<svelte:window onkeydown={shortcut} />
{#if local}
	<Button
		bind:ref={saveButton}
		variant="ghost"
		size="icon"
		class="size-10 cursor-pointer rounded-full border-0 bg-key font-medium text-paper hover:bg-key/85 sm:w-auto sm:min-w-24 sm:px-4"
		aria-label="Save changes"
		title={`Save changes (${mac ? '⌘S' : 'Ctrl+S'})`}
		disabled={!playground.dirty || playground.saving}
		onclick={() => quickSave(false)}
	>
		<Save aria-hidden="true" class="size-4" />
		<span class="hidden sm:inline">Save</span>
	</Button>
{/if}
<Popover.Root
	bind:open
	onOpenChange={(next) => {
		if (next) prepare(local && !playground.stale ? 'update' : 'new');
	}}
>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				size="icon"
				class={[
					'size-10 cursor-pointer rounded-full border-0 font-medium [view-transition-name:rustier-header-save]',
					!local && 'bg-key text-paper hover:bg-key/85 sm:w-auto sm:min-w-24 sm:px-4'
				]}
				aria-label={local ? 'Snippet options' : 'Save snippet'}
				title={local ? 'Snippet options' : `Save snippet (${mac ? '⌘S' : 'Ctrl+S'})`}
			>
				<Bookmark aria-hidden="true" class="size-4" fill={local ? 'currentColor' : 'none'} />
				{#if !local}<span class="hidden sm:inline">Save</span>{/if}
			</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content
		class="playground rounded-xl border-print/20 bg-editor-paper shadow-xl shadow-key/15"
		align="end"
		aria-labelledby={`${id}-heading`}
		onCloseAutoFocus={(event) => {
			if (!returnToEditor) return;
			event.preventDefault();
			void tick().then(() =>
				document
					.querySelector<HTMLElement>(`[aria-label="${playground.source.selectedFile} editor"]`)
					?.focus()
			);
		}}
	>
		<form
			onsubmit={(event) => {
				event.preventDefault();
				void save();
			}}
			class="space-y-3"
		>
			{#if mode === 'update' && local}
				<div class="flex items-center justify-between gap-2">
					<h2 id={`${id}-heading`} class="truncate font-bold" title={local.title}>{local.title}</h2>
					<Button size="icon" variant="ghost" aria-label="Rename" onclick={() => prepare('rename')}
						><Pencil class="size-4" /></Button
					>
				</div>
				<RelativeTime updated={local.updated} />
			{:else}
				<h2 id={`${id}-heading`} class="font-bold">
					{mode === 'copy' ? 'Save as' : mode === 'rename' ? 'Rename snippet' : 'Save snippet'}
				</h2>
				<label class="block" for={`${id}-title`}>Title</label>
				<Input
					id={`${id}-title`}
					bind:value={title}
					required
					maxlength={MAX_TITLE_LENGTH}
					placeholder="My Rust snippet"
					{@attach (input: HTMLInputElement) => {
						input.select();
					}}
				/>
			{/if}
			<p class="text-on-ink-surface-variant">Saved in this browser only. Use Copy link to share.</p>
			<div class="flex flex-wrap gap-2">
				<Button
					type="submit"
					class="grow rounded-full border-0 px-2"
					{disabled}
					loading={playground.saving}
				>
					{#if mode === 'new' && !playground.saving}<Bookmark
							aria-hidden="true"
							class="size-4"
						/>{/if}
					{label}
					{#if mode === 'update'}<kbd>{mac ? '⌘S' : 'Ctrl+S'}</kbd>{/if}
				</Button>
				{#if mode === 'new' || mode === 'update'}
					<CopyLink source={{ ...playground.snapshot, title }} oncopied={close} />
				{/if}
			</div>
			{#if playground.saved.error}<p role="alert">{playground.saved.error}</p>{/if}
		</form>
		{#if mode === 'update' || (mode === 'new' && playground.dirty)}
			<div class={['mt-3 flex flex-col', mode === 'update' && 'border-t border-ink-outline pt-2']}>
				{#if local && !playground.stale}
					<Button variant="ghost" class="justify-between px-2" onclick={() => prepare('copy')}
						>Save as… <kbd>{mac ? '⇧⌘S' : 'Ctrl+Shift+S'}</kbd></Button
					>
				{/if}
				{#if playground.dirty}
					<Button
						variant="ghost"
						class="justify-start px-2"
						onclick={() => {
							playground.revert();
							close();
						}}
					>
						<RotateCcw class="size-4" />{playground.selected.includes(':')
							? 'Revert changes'
							: 'Reset example'}
					</Button>
				{/if}
				{#if local && !playground.stale}
					<Button
						variant="ghost"
						class="justify-start px-2"
						onclick={() => {
							if (local) void playground.remove(local);
							close();
						}}><Trash2 class="size-4" /> Removed</Button
					>
				{/if}
			</div>
		{/if}
	</Popover.Content>
</Popover.Root>
