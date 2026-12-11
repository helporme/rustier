<script lang="ts">
	import { resolve } from '$app/paths';
	import { home, sections, type Article } from '../catalog';

	let { current }: { current: Article } = $props();
</script>

{#snippet link(item: Article)}
	<a
		href={resolve(item.route)}
		aria-current={item.route === current.route ? 'page' : undefined}
		class={[
			'block px-2.5 py-1 leading-snug font-normal underline-offset-4',
			item.route === current.route ? 'text-on-java-surface underline' : 'hover:underline'
		]}>{item.title}</a
	>
{/snippet}
<nav aria-label="Documentation topics" class="space-y-4 text-reading">
	{@render link(home)}
	{#each sections as group (group.overview.route)}
		<div>
			<p class="mb-1 px-2.5 py-1.5 font-extrabold">{group.overview.title}</p>
			<ul class="pl-2">
				{#each group.pages as item (item.route)}<li>{@render link(item)}</li>{/each}
			</ul>
		</div>
	{/each}
</nav>
