<script lang="ts">
	import { resolve } from '$app/paths';
	import GuideTitle from './guide-title.svelte';
	import { topics, quickStarts, category, type Article } from '../catalog';

	let { current }: { current: Article } = $props();
	const expanded = $derived(
		current.route === '/docs/quick-start' || current.route.startsWith('/docs/quick-start/')
	);
</script>

{#snippet link(item: Article)}
	<a
		href={resolve(item.route)}
		aria-current={item.route === current.route ? 'page' : undefined}
		class="block border-l-2 border-transparent py-1.5 pl-3 text-print/75 hover:text-key hover:underline aria-[current=page]:border-signal aria-[current=page]:font-semibold aria-[current=page]:text-key group-hover:aria-[current=page]:border-transparent"
	>
		<GuideTitle route={item.route} variant="sidebar">{item.title}</GuideTitle>
	</a>
{/snippet}

<nav aria-label="Documentation topics" class="pb-5 text-sm leading-snug">
	<h2 class="py-1.5 pl-3 font-semibold text-print">{category}</h2>
	<ul class="group">
		{#each topics as item (item.route)}
			<li>
				{@render link(item)}
				{#if item.route === '/docs/quick-start' && expanded}
					<ul class="mt-1 ml-3 border-l border-print/15">
						{#each quickStarts as guide (guide.route)}
							<li class="-ml-px">{@render link(guide)}</li>
						{/each}
					</ul>
				{/if}
			</li>
		{/each}
	</ul>
</nav>
