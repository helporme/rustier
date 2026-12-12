<script lang="ts">
	import { onMount } from 'svelte';
	let { updated }: { updated: number } = $props();
	let now = $state(Date.now());
	onMount(() => {
		const timer = setInterval(() => (now = Date.now()), 60000);
		return () => clearInterval(timer);
	});
	const minutes = $derived(Math.floor((now - updated) / 60000));
</script>

{#if updated}
	<time
		class="shrink-0 text-on-ink-surface-variant"
		datetime={new Date(updated).toISOString()}
		title={new Date(updated).toLocaleString()}
	>
		{minutes < 1
			? 'Just now'
			: minutes < 60
				? `${minutes}m ago`
				: minutes < 1440
					? `${Math.floor(minutes / 60)}h ago`
					: `${Math.floor(minutes / 1440)}d ago`}
	</time>
{/if}
