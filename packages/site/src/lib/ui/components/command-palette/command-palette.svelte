<script lang="ts">
	import { Command, Dialog } from 'bits-ui';
	import { Search, X } from '@lucide/svelte';
	import type { Snippet } from 'svelte';
	import { cn } from '#lib/ui/utils';

	let {
		open = $bindable(false),
		query = $bindable(''),
		label,
		triggerClass,
		trigger,
		children,
		shouldFilter = true
	}: {
		open?: boolean;
		query?: string;
		label: string;
		triggerClass?: string;
		trigger: Snippet;
		children: Snippet;
		shouldFilter?: boolean;
	} = $props();
	let input: HTMLInputElement | null = $state(null);
</script>

<Dialog.Root bind:open>
	<Dialog.Trigger
		aria-label={label}
		class={cn(
			'inline-flex h-9 items-center gap-2 rounded-md border border-ink-outline bg-ink-surface-bright px-2.5 text-sm font-bold text-on-ink-surface hover:border-rust-outline',
			triggerClass
		)}
	>
		<Search aria-hidden="true" class="size-4" />{@render trigger()}
	</Dialog.Trigger>
	{#if open}<Dialog.Portal>
			<Dialog.Overlay class="fixed inset-0 z-50 bg-ink/50" />
			<Dialog.Content
				onOpenAutoFocus={(event) => {
					query = '';
					if (input) {
						event.preventDefault();
						input.focus({ preventScroll: true });
					}
				}}
				class="fixed top-[min(14dvh,6rem)] left-1/2 z-50 w-[calc(100%-2rem)] max-w-xl -translate-x-1/2 overflow-hidden rounded-lg border border-ink-outline bg-ink-surface-bright text-on-ink-surface shadow-lg"
			>
				<Dialog.Title class="sr-only">{label}</Dialog.Title>
				<Dialog.Description class="sr-only"
					>Use the arrow keys to choose a result and Enter to open it.</Dialog.Description
				>
				<Command.Root {label} {shouldFilter} loop vimBindings={false}>
					<div class="flex items-center gap-3 border-b border-ink-outline px-4">
						<Search aria-hidden="true" class="size-5 shrink-0" />
						<Command.Input
							bind:ref={input}
							bind:value={query}
							placeholder={label}
							class="h-14 min-w-0 flex-1 bg-transparent text-lg outline-none"
						/>
						<Dialog.Close aria-label="Close search" class="rounded p-2 hover:bg-ink-surface"
							><X class="size-4" /></Dialog.Close
						>
					</div>
					<Command.List class="max-h-[min(55dvh,26rem)] overflow-y-auto overscroll-contain p-2">
						<Command.Viewport
							class="[&_[data-selected]]:bg-java-surface [&_[data-selected]]:text-on-java-surface [&_[role=option]]:flex [&_[role=option]]:cursor-pointer [&_[role=option]]:flex-col [&_[role=option]]:rounded [&_[role=option]]:px-3 [&_[role=option]]:py-2"
						>
							{@render children()}
						</Command.Viewport>
					</Command.List>
				</Command.Root>
				<div
					class="flex gap-4 border-t border-ink-outline px-4 py-2 text-ui text-on-ink-surface-variant"
				>
					<span>↑ ↓ Navigate</span><span>↵ Open</span><span>Esc Close</span>
				</div>
			</Dialog.Content>
		</Dialog.Portal>{/if}
</Dialog.Root>
