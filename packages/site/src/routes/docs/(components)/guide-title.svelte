<script lang="ts" module>
	import type { Snippet } from 'svelte';
	import type { Article } from '../catalog';
	import astro from '#lib/assets/astro.svg'; // astro.build/assets/press/astro-icon-dark.svg
	import nuxt from '#lib/assets/nuxt.svg'; // nuxt.com/assets/design-kit/icon-green.svg
	import solid from '#lib/assets/solid.svg'; // www.solidjs.com/img/logos/icon/solid-icon-light.svg
	import svelte from '#lib/assets/svelte.svg'; // github.com/sveltejs/branding/blob/master/svelte-logo.svg
	import vite from '#lib/assets/vite.svg'; // vite.dev/logo.svg
	import tsdown from '#lib/assets/tsdown.svg'; // tsdown.dev/tsdown.svg

	const logos: Partial<Record<Article['route'], string>> = {
		'/docs/quick-start/astro': astro,
		'/docs/quick-start/nuxt': nuxt,
		'/docs/quick-start/sveltekit': svelte,
		'/docs/quick-start/solid': solid,
		'/docs/quick-start/solidstart': solid,
		'/docs/quick-start/vite': vite,
		'/docs/quick-start/library': tsdown,
		'/docs/quick-start/tui': tsdown,
		'/docs/quick-start/cli': tsdown
	};
</script>

<script lang="ts">
	let {
		route,
		variant,
		children
	}: {
		route: Article['route'];
		variant: 'card' | 'heading' | 'sidebar';
		children: Snippet;
	} = $props();
	const logo = $derived(logos[route]);
</script>

{#if !logo}
	{@render children()}
{:else}
	<span class={['flex items-center', variant === 'sidebar' ? 'gap-2' : 'gap-3']}>
		{#if logo !== tsdown || variant === 'sidebar'}
			<img
				src={logo}
				alt=""
				class={[
					'shrink-0 object-contain',
					variant === 'heading' ? 'size-[.8em]' : variant === 'card' ? 'size-6' : 'size-4'
				]}
			/>
		{/if}
		{@render children()}
		{#if logo === tsdown && variant !== 'sidebar'}
			<span
				class={[
					'inline-flex items-center font-grotesk font-normal tracking-normal text-print/60',
					variant === 'heading' ? 'text-[.42em]' : 'text-base'
				]}>(<img src={tsdown} alt="" class="mr-1 size-[1.25em]" />tsdown)</span
			>
		{/if}
	</span>
{/if}
