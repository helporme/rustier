<script lang="ts" module>
	import rustIcon from '#lib/assets/rust.svg';
	import typescriptIcon from '#lib/assets/typescript.svg';
	import * as Tabs from '#lib/ui/components/tabs';
	import { Button } from '#lib/ui/components/button';
	import { tick, type Snippet } from 'svelte';
</script>

<script lang="ts">
	let {
		filename = 'index.ts',
		hasRust,
		onAddRust,
		actions
	}: {
		filename?: string;
		hasRust: boolean;
		onAddRust?: () => void;
		actions?: Snippet;
	} = $props();
	const canAddRust = $derived(!hasRust && onAddRust !== undefined);
	let rustTab = $state<HTMLButtonElement | null>(null);

	async function addRust() {
		onAddRust?.();
		await tick();
		rustTab?.focus();
	}
</script>

<div class="flex min-w-0 shrink-0 items-stretch bg-ink-surface">
	<Tabs.List aria-label="Source files" class={canAddRust ? 'after:hidden' : 'flex-1'}>
		<Tabs.Trigger value="index.ts">
			<img src={typescriptIcon} alt="" class="size-4 shrink-0" />
			{filename}
		</Tabs.Trigger>
		{#if hasRust}
			<Tabs.Trigger value="playground.rs" bind:ref={rustTab}>
				<span
					aria-hidden="true"
					class="size-4 shrink-0 bg-current"
					style:mask={`url(${rustIcon}) center / contain no-repeat`}
				></span>
				playground.rs
			</Tabs.Trigger>
		{/if}
	</Tabs.List>
	{#if canAddRust}
		<div class="min-w-0 flex-1 border-b border-ink-outline">
			<Button
				variant="ghost"
				class="h-full rounded-none border-0 px-4 font-code text-ui font-normal text-on-ink-surface-variant"
				onclick={addRust}
			>
				+ playground.rs
			</Button>
		</div>
	{/if}
	{#if actions}
		<div class="flex shrink-0 items-center gap-1 border-b border-ink-outline px-1.5">
			{@render actions()}
		</div>
	{/if}
</div>
