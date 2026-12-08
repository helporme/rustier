<script lang="ts">
	import { onMount } from 'svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let clientGreeting = $state('');

	onMount(async () => {
		const { greet } = await import('./client');
		clientGreeting = greet();
	});
</script>

<h1>{data.greeting}</h1>
<p>{clientGreeting}</p>
