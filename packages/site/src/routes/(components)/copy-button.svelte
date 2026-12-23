<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	let { value, label }: { value: string; label: string } = $props();
	let status = $state('');
	async function copy() {
		try {
			await navigator.clipboard.writeText(value);
			status = 'Copied';
		} catch {
			status = 'Select and copy manually';
		}
	}
</script>

<Button
	variant="ghost"
	size="icon"
	class="size-11 cursor-pointer rounded-full focus-visible:outline-signal lg:size-9"
	aria-label={'Copy ' + label}
	title={status || 'Copy ' + label}
	onclick={copy}
>
	{#if status === 'Copied'}<Check class="size-5" />{:else}<Copy class="size-5" />{/if}
</Button>
<span role="status" class={status === 'Copied' ? 'sr-only' : 'text-sm'}>{status}</span>
