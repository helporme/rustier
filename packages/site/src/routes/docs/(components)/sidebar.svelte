<script lang="ts">
	import { resolve } from '$app/paths';
	import { home, sections, type Article } from '../catalog';

	let { current }: { current: Article } = $props();
</script>

{#snippet link(item: Article, section = false)}
	<a
		href={resolve(item.route)}
		aria-current={item.route === current.route ? 'page' : undefined}
		class={[
			'block border-l-2 border-transparent py-1.5 pl-3 hover:text-key hover:underline aria-[current=page]:border-signal aria-[current=page]:font-semibold aria-[current=page]:text-key',
			section ? 'font-semibold text-print' : 'text-print/75'
		]}>{item.title}</a
	>
{/snippet}

<nav aria-label="Documentation topics" class="space-y-5 pb-5 text-sm leading-snug">
	{@render link(home, true)}
	{#each sections as group (group.overview.route)}
		<div>
			{@render link(group.overview, true)}
			<ul>
				{#each group.pages as item (item.route)}<li>{@render link(item)}</li>{/each}
			</ul>
		</div>
	{/each}
</nav>
