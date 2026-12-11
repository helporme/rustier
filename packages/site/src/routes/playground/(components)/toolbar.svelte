<script lang="ts">
	import { Play } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import SiteBrand from '../../(components)/site-brand.svelte';
	import ExamplePicker from './examples/example-picker.svelte';
	import SavePopover from './snippets/save-popover.svelte';
	import type { SavedSnippets } from './snippets/saved-snippets.svelte';

	let {
		selected,
		title,
		saved,
		pending = false,
		saving = false,
		copied = false,
		saveError = '',
		onsave,
		onrun
	}: {
		selected: string;
		title: string;
		saved: SavedSnippets;
		pending?: boolean;
		saving?: boolean;
		copied?: boolean;
		saveError?: string;
		onsave: (title: string, copy: boolean) => Promise<boolean>;
		onrun: () => void;
	} = $props();
</script>

<header
	class="flex min-h-toolbar shrink-0 items-center justify-between gap-2 border-b border-ink-outline bg-rust-surface px-3 py-2 text-on-ink-surface [view-transition-name:rustier-header] sm:gap-4 sm:px-6"
>
	<div class="flex min-w-0 flex-1 items-center gap-2 sm:gap-4">
		<h1 class="flex shrink-0 items-center gap-3">
			<SiteBrand wordmarkClass="hidden sm:inline" />
			<span class="sr-only">playground</span>
		</h1>
		<ExamplePicker {selected} {title} {saved} />
	</div>
	<div class="flex shrink-0 items-center gap-2">
		<SavePopover {title} {saving} {copied} error={saveError} {onsave} />
		<Button
			onclick={onrun}
			disabled={pending}
			aria-busy={pending}
			aria-label={pending ? 'Running…' : 'Run'}
			class="w-10 px-0 [view-transition-name:rustier-header-run] min-[30rem]:w-auto min-[30rem]:px-5"
		>
			<Play aria-hidden="true" class="size-3 fill-current" />
			<span class="hidden min-[30rem]:inline">{pending ? 'Running…' : 'Run'}</span>
		</Button>
	</div>
</header>
