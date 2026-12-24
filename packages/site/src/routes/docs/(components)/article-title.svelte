<script lang="ts">
	import { page } from '$app/state';
	import type { HTMLAttributes } from 'svelte/elements';
	import GuideTitle from './guide-title.svelte';

	let { children, id }: HTMLAttributes<HTMLHeadingElement> = $props();
</script>

<h1 {id}>
	<GuideTitle route={page.data.article.route} variant="heading">{@render children?.()}</GuideTitle>
</h1>
