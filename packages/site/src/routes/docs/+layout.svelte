<script lang="ts" module>
	import { resolve } from '$app/paths';
	import { scrollY } from 'svelte/reactivity/window';
	import { ChevronRight } from '@lucide/svelte';
	import { Button } from '#lib/ui/components/button';
	import { GithubIcon, Logo } from '#lib/ui/components/icons';
	import { Input } from '#lib/ui/components/input';
	import Sidebar from './(components)/sidebar.svelte';
	import DocSearch from './(components)/doc-search.svelte';
	import Outline from './(components)/outline.svelte';
	import MobileMenu from './(components)/mobile-menu.svelte';
	import { category } from './catalog';
	import type { LayoutProps } from './$types';
	import './docs.css';

	const iconLink = 'grid size-11 place-items-center hover:text-signal focus-visible:outline-print';
	const rail =
		'hidden min-w-0 lg:sticky lg:top-toolbar lg:block lg:max-h-[calc(100dvh-var(--spacing-toolbar)-1rem)] lg:overflow-y-auto lg:pt-12';
</script>

<script lang="ts">
	let { data, children }: LayoutProps = $props();
	const directory = $derived(data.article.route === '/docs/quick-start');
	let clearHeader = $state(false);

	function trackClearance(layout: HTMLElement) {
		const logo = layout.querySelector('header > a')!;
		const navigation = layout.querySelector('header > nav')!;
		const main = layout.querySelector('main')!;
		// The Quick start grid is wider than an article, and the shortcut
		// width varies by platform. Check both edges of the reading column.
		const observer = new ResizeObserver(() => {
			const content = main.getBoundingClientRect();
			clearHeader =
				logo.getBoundingClientRect().right <= content.left &&
				content.right <= navigation.getBoundingClientRect().left;
		});
		for (const element of [layout, logo, navigation, main]) {
			observer.observe(element);
		}
		return () => observer.disconnect();
	}
</script>

<svelte:head>
	<title>{data.article.title} · Rustier docs</title>
	<meta name="description" content={data.article.description} />
</svelte:head>

<div
	class="min-h-dvh bg-paper font-grotesk text-print selection:bg-signal selection:text-key"
	{@attach trackClearance}
>
	<header
		class={[
			'sticky top-0 z-30 flex h-toolbar items-center gap-1 border-b bg-paper px-3 text-key sm:gap-5 sm:px-5',
			(scrollY.current ?? 0) > 0 ? 'border-print/15' : 'border-transparent',
			clearHeader &&
				'lg:pointer-events-none lg:border-transparent lg:bg-transparent lg:[&>*]:pointer-events-auto'
		]}
	>
		<a href="{resolve('/')}#home" aria-label="Rustier home" class={iconLink}>
			<Logo class="size-6 [view-transition-name:rustier-logo]" aria-hidden="true" />
		</a>
		<MobileMenu current={data.article} />
		<nav aria-label="Main navigation" class="ml-auto flex items-center gap-1 sm:gap-5">
			<DocSearch />
			<Button
				href={resolve('/playground/[[slug]]', {})}
				variant="ghost"
				class="h-9 rounded-full bg-key px-4 font-grotesk font-medium text-paper [view-transition-name:rustier-header-playground] hover:bg-key/85"
				>Playground</Button
			>
			<a
				href="https://github.com/helporme/rustier"
				aria-label="Rustier on GitHub"
				rel="external"
				class={iconLink}
			>
				<GithubIcon class="size-6 [view-transition-name:rustier-header-github]" />
			</a>
		</nav>
	</header>
	<div
		class="mx-auto grid max-w-[86rem] items-start px-5 sm:px-8 lg:grid-cols-[13rem_minmax(0,1fr)_11rem] lg:gap-x-8 xl:grid-cols-[15rem_minmax(0,1fr)_12rem] xl:gap-x-14"
	>
		<aside class={[rail, 'pr-3 lg:overscroll-contain']}>
			<Sidebar current={data.article} />
		</aside>
		<main
			class={[
				'mx-auto w-full min-w-0 pt-8 pb-16 text-reading lg:pt-12',
				directory ? 'lg:col-span-2' : 'max-w-[72ch]'
			]}
		>
			<form
				role="search"
				method="get"
				class="mb-6 hidden gap-2 text-sm [@media(scripting:none)]:flex"
			>
				<Input
					name="q"
					value={data.query ?? ''}
					aria-label="Search documentation"
					placeholder="Search docs"
					class="flex-1 rounded-full border-print/20 bg-paper px-4 font-grotesk focus-visible:outline-print"
				/>
				<Button
					type="submit"
					variant="ghost"
					class="rounded-full bg-key px-4 font-grotesk font-medium text-paper hover:bg-key/85"
					>Search</Button
				>
			</form>
			{#if data.query}
				<section aria-label="Search results" class="mb-8 border-b border-print/20 pb-6">
					<p class="mb-2 wrap-anywhere">Results for “{data.query}”</p>
					{#each data.results as hit (hit.id)}
						<a
							class="block py-1 underline decoration-signal underline-offset-4"
							href="{resolve(hit.route)}{hit.fragment ?? ''}"
						>
							{hit.title}{#if hit.context}
								· {hit.context}{/if}
						</a>
					{:else}
						<p>No matching topics.</p>
					{/each}
					<a class="text-sm underline" href={resolve(data.article.route)}>Clear search</a>
				</section>
			{/if}
			<nav aria-label="Breadcrumb" class="mb-6 flex items-center gap-2 text-sm text-print/75">
				<a href={resolve('/docs')} class="hover:underline">Docs</a>
				<ChevronRight class="size-3" />
				{category}
				{#if data.article.route.startsWith('/docs/quick-start/')}
					<ChevronRight class="size-3" />
					<a href={resolve('/docs/quick-start')} class="hover:underline">Quick start</a>
				{/if}
			</nav>
			<article class="docs-article">{@render children()}</article>
			<nav
				aria-label="Adjacent articles"
				class="mt-14 grid gap-6 border-t border-print/20 pt-6 leading-snug sm:grid-cols-2"
			>
				{#if data.previous}
					<a
						rel="prev"
						href={resolve(data.previous.route)}
						class="decoration-signal underline-offset-4 hover:underline"
					>
						<small class="mb-1 block text-print/70">← Previous</small>{data.previous.title}
					</a>
				{/if}
				{#if data.next}
					<a
						rel="next"
						href={resolve(data.next.route)}
						class="text-right decoration-signal underline-offset-4 hover:underline sm:col-start-2"
					>
						<small class="mb-1 block text-print/70">Next →</small>{data.next.title}
					</a>
				{/if}
			</nav>
		</main>
		{#if !directory}
			<aside class={rail}>
				{#key data.article.route}<Outline headings={data.article.headings} />{/key}
			</aside>
		{/if}
	</div>
</div>
