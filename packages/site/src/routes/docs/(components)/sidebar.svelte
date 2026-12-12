<script lang="ts" module>
	import { resolve } from '$app/paths';
	import { BookOpen, Compass, ListTree, Wrench } from '@lucide/svelte';
	import { home, sections, type Article } from '../catalog';
	const icons: Record<string, typeof BookOpen> = {
		'/docs/tutorials': BookOpen,
		'/docs/how-to': Wrench,
		'/docs/reference': ListTree,
		'/docs/explanation': Compass
	};
</script>

<script lang="ts">
	let { current }: { current: Article } = $props();
</script>

{#snippet link(item: Article)}
	<a
		href={resolve(item.route)}
		aria-current={item.route === current.route ? 'page' : undefined}
		class="block rounded-md px-3 py-1.5 leading-snug text-on-rust-surface hover:bg-ink-surface aria-[current=page]:bg-rust-surface-dim aria-[current=page]:font-bold aria-[current=page]:text-rust"
		>{item.title}</a
	>
{/snippet}
<nav aria-label="Documentation topics" class="space-y-5 pb-5 text-[0.9375rem]">
	{@render link(home)}
	{#each sections as group (group.overview.route)}
		{@const Icon = icons[group.overview.route]}
		<div>
			<a
				href={resolve(group.overview.route)}
				aria-current={current.route === group.overview.route ? 'page' : undefined}
				class="mb-1 flex items-center gap-2 px-3 py-1 font-bold hover:text-rust aria-[current=page]:text-rust"
			>
				<Icon aria-hidden="true" class="size-4 text-rust" />{group.overview.title}
			</a>
			<ul class="ml-5 border-l border-ink-outline pl-1.5">
				{#each group.pages as item (item.route)}<li>{@render link(item)}</li>{/each}
			</ul>
		</div>
	{/each}
</nav>
