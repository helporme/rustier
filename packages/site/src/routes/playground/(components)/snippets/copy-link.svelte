<script lang="ts">
	import { resolve } from '$app/paths';
	import { SvelteURL } from 'svelte/reactivity';
	import { Copy } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { Input } from '#lib/ui/components/input';
	import { createShareUrl, type SharedSource } from '#lib/playground/share';

	let {
		source,
		oncopied,
		menu = false
	}: { source: SharedSource; oncopied: () => void; menu?: boolean } = $props();
	let copying = $state(false);
	let fallback = $state('');
	let error = $state('');

	async function copy() {
		copying = true;
		error = fallback = '';
		const url = new SvelteURL(resolve('/playground/[[slug]]', {}), location.origin);
		const { title, typescript, rust, initialFile } = source;
		const link = createShareUrl(url, { title: title.trim(), typescript, rust, initialFile });
		try {
			// Safari needs the clipboard request during the click, before compression finishes.
			if (navigator.clipboard?.write && typeof ClipboardItem !== 'undefined') {
				const text = link.then((href) => new Blob([href], { type: 'text/plain' }));
				await Promise.all([
					text,
					navigator.clipboard.write([new ClipboardItem({ 'text/plain': text })])
				]);
			} else {
				const href = await link;
				if (!navigator.clipboard?.writeText) {
					fallback = href;
					return;
				}
				await navigator.clipboard.writeText(href);
			}
			oncopied();
		} catch {
			try {
				fallback = await link;
			} catch (reason) {
				error = reason instanceof Error ? reason.message : 'Could not create link.';
			}
		} finally {
			copying = false;
		}
	}
</script>

<Button
	variant={menu ? 'ghost' : 'outline'}
	class={menu ? 'justify-start px-3' : 'grow rounded-sm bg-ink-surface-bright px-2'}
	disabled={!source.title.trim()}
	loading={copying}
	onclick={copy}
>
	{#if !copying}<Copy aria-hidden="true" class="size-4" />{/if} Copy link
</Button>
{#if fallback}
	<div class="w-full space-y-2">
		<p role="status">Clipboard unavailable. Copy this link manually:</p>
		<Input
			aria-label="Share link"
			readonly
			value={fallback}
			onfocus={(event) => event.currentTarget.select()}
			onclick={(event) => event.currentTarget.select()}
		/>
	</div>
{:else if error}
	<p class="w-full" role="alert">{error}</p>
{/if}
