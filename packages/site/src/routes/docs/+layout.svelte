<script lang="ts">
	import { resolve } from '$app/paths';
	import { ChevronRight } from '@lucide/svelte';
	import SiteHeader from '../(components)/site-header.svelte';
	import Sidebar from './(components)/sidebar.svelte';
	import DocSearch from './(components)/doc-search.svelte';
	import Outline from './(components)/outline.svelte';
	import MobileMenu from './(components)/mobile-menu.svelte';
	import { scrollY } from 'svelte/reactivity/window';
	import { sections } from './catalog';
	import type { LayoutProps } from './$types';
	import './docs.css';

	let { data, children }: LayoutProps = $props();
	const group = $derived(
		sections.find(
			({ overview }) =>
				data.article.route === overview.route || data.article.route.startsWith(overview.route + '/')
		)?.overview
	);
</script>

<svelte:head>
	<title>{data.article.title} · Rustier docs</title>
	<meta name="description" content={data.article.description} />
</svelte:head>
<div class="min-h-dvh bg-rust-surface text-on-ink-surface">
	<div
		class={[
			'sticky top-0 z-30 bg-rust-surface',
			(scrollY.current ?? 0) > 0 &&
				'after:pointer-events-none after:absolute after:inset-x-0 after:bottom-0 after:border-b after:border-ink-outline'
		]}
	>
		<SiteHeader>
			{#snippet search()}<DocSearch />{/snippet}
			{#snippet mobileMenu()}<MobileMenu current={data.article} />{/snippet}
		</SiteHeader>
	</div>
	<div class="mx-auto max-w-screen-2xl px-5">
		<div
			class="grid min-w-0 items-start gap-y-7 pt-6 lg:grid-cols-[14rem_minmax(0,1fr)_11rem] lg:gap-x-6 lg:pt-8 xl:grid-cols-[16rem_minmax(0,1fr)_12rem] xl:gap-x-9"
		>
			<aside
				class="hidden min-w-0 pr-1 lg:sticky lg:top-reading-inset lg:block lg:max-h-[calc(100dvh-var(--spacing-reading-inset)-1rem)] lg:overflow-y-auto lg:overscroll-contain"
			>
				<Sidebar current={data.article} />
			</aside>
			<main class="mx-auto w-full max-w-[72ch] min-w-0 pb-12 text-reading lg:pl-3 xl:pl-5">
				<nav
					aria-label="Breadcrumb"
					class="mb-3 flex items-center gap-1 text-base text-on-ink-surface-variant"
				>
					<a href={resolve('/docs')} class="hover:underline">Docs</a>
					{#if group}<ChevronRight class="size-3" /><a
							href={resolve(group.route)}
							class="hover:underline">{group.title}</a
						>{/if}
				</nav>
				<article class="docs-article">{@render children()}</article>
				<nav
					aria-label="Adjacent articles"
					class="mt-8 grid gap-2 border-t border-ink-outline pt-5 sm:grid-cols-2"
				>
					{#if data.previous}<a
							rel="prev"
							href={resolve(data.previous.route)}
							class="rounded-md border border-ink-outline bg-ink-surface-bright p-3 hover:underline"
							><small class="block">← Previous</small><strong>{data.previous.title}</strong></a
						>{/if}
					{#if data.next}<a
							rel="next"
							href={resolve(data.next.route)}
							class="rounded-md border border-ink-outline bg-ink-surface-bright p-3 text-right hover:underline sm:col-start-2"
							><small class="block">Next →</small><strong>{data.next.title}</strong></a
						>{/if}
				</nav>
			</main>
			<aside
				class="hidden min-w-0 lg:sticky lg:top-reading-inset lg:block lg:max-h-[calc(100dvh-var(--spacing-reading-inset)-1rem)] lg:overflow-y-auto"
			>
				{#key data.article.route}<Outline headings={data.article.headings} />{/key}
			</aside>
		</div>
	</div>
</div>
