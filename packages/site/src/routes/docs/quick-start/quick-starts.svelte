<script lang="ts" module>
	import { resolve } from '$app/paths';
	import GuideTitle from '../(components)/guide-title.svelte';
	import { quickStarts } from '../catalog';
</script>

<div class="@container">
	<div class="grid gap-4 @lg:grid-cols-2 @3xl:grid-cols-3">
		{#each quickStarts as guide (guide.route)}
			<a
				href={resolve(guide.route)}
				class="rounded-xl border border-ink-outline bg-paper p-5 no-underline! hover:border-signal focus-visible:outline-signal @3xl:p-6"
			>
				<span class="block text-lg font-medium text-key">
					<GuideTitle route={guide.route} variant="card">{guide.title}</GuideTitle>
				</span>
				<span class="mt-3 block text-base leading-snug text-print/80">{guide.description}</span>
			</a>
		{/each}
	</div>
</div>
