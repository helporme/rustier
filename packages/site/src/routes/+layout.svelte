<script lang="ts">
	import './layout.css';
	import { setLucideProps } from '@lucide/svelte';
	import { ModeWatcher } from 'mode-watcher';
	import { page } from '$app/state';
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';
	import { setupPageTransitions } from './(components)/page-transitions';

	let { children }: LayoutProps = $props();
	const cover = $derived(page.route.id === '/');

	setLucideProps({ strokeWidth: 2 });
	setupPageTransitions();
</script>

<svelte:head>
	<link rel="icon" type="image/svg+xml" sizes="any" href={favicon} />
	<title>rustier</title>
</svelte:head>

<!-- Match --color-paper and --color-rust-surface in lib/ui/theme.css; browser metadata needs concrete colors. -->
<ModeWatcher
	modeStorageKey="rustier-theme"
	themeColors={cover
		? { light: '#f3f2ee', dark: '#f3f2ee' }
		: { light: '#fff9ec', dark: '#231b18' }}
/>
{@render children()}
