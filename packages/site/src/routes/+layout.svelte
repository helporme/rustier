<script lang="ts">
	import './layout.css';
	import { setLucideProps } from '@lucide/svelte';
	import { ModeWatcher } from 'mode-watcher';
	import { page } from '$app/state';
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';
	import { setupPageTransitions } from './(components)/page-transitions';

	let { children }: LayoutProps = $props();
	const themeColors = $derived(
		page.error
			? { light: '#000000', dark: '#000000' }
			: page.route.id === '/ui'
				? { light: '#fff9ec', dark: '#231b18' }
				: { light: '#f3f2ee', dark: '#f3f2ee' }
	);

	setLucideProps({ strokeWidth: 2 });
	setupPageTransitions();
</script>

<svelte:head>
	<link rel="icon" type="image/svg+xml" sizes="any" href={favicon} />
	<title>rustier</title>
</svelte:head>

<ModeWatcher modeStorageKey="rustier-theme" {themeColors} />
{@render children()}
