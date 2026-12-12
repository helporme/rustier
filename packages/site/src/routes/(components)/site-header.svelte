<script lang="ts" module>
	import manual from '#lib/assets/manual.svg';
	import playground from '#lib/assets/playground.svg';
	import { resolve } from '$app/paths';
	import { GithubIcon } from '#lib/ui/components/icons';
	import { Button } from '#lib/ui/components/button';
	import { ThemeToggle } from '#lib/ui/components/theme-toggle';
	import type { Snippet } from 'svelte';
	import SiteBrand from './site-brand.svelte';
</script>

<script lang="ts">
	let {
		prominent = false,
		search,
		mobileMenu
	}: { prominent?: boolean; search?: Snippet; mobileMenu?: Snippet } = $props();
</script>

<header
	class={[
		'mx-auto flex items-center justify-between [view-transition-name:rustier-header]',
		search
			? 'h-toolbar max-w-screen-2xl gap-2 px-3 sm:px-6'
			: ['w-[90%] max-w-6xl', prominent ? 'h-full' : 'py-4 sm:py-5']
	]}
>
	<div class="flex items-center gap-2 sm:gap-5">
		<SiteBrand {prominent} wordmarkClass={search ? 'hidden min-[23rem]:inline' : undefined} />
		{@render search?.()}
	</div>
	<nav aria-label="Main navigation" class="flex items-center gap-0.5 font-bold sm:gap-2">
		{#if !search}
			<a href="{resolve('/')}#how" class="hidden px-2 text-ui hover:text-rust md:block lg:px-3"
				>How it works</a
			>
			<a href="{resolve('/')}#uses" class="hidden px-2 text-ui hover:text-rust md:block lg:px-3"
				>Use cases</a
			>
			<Button
				href={resolve('/docs')}
				aria-label="Docs"
				title="Docs"
				variant="ghost"
				class="size-10 p-0 sm:w-auto sm:px-2 lg:px-3"
			>
				<img src={manual} alt="" class="h-5 w-6 shrink-0" /><span class="hidden sm:inline"
					>Docs</span
				>
			</Button>
		{/if}
		<Button
			href={resolve('/playground/[[slug]]', {})}
			variant="ghost"
			title="Playground"
			aria-label="Playground"
			class={[
				'size-10 p-0 [view-transition-name:rustier-header-playground]',
				!search && 'sm:w-auto sm:px-2 lg:px-3'
			]}
		>
			<img src={playground} alt="" class="size-5 shrink-0" />
			{#if !search}<span class="hidden sm:inline">Playground</span>{/if}
		</Button>
		<Button
			href="https://github.com/helporme/rustier"
			aria-label="GitHub"
			title="GitHub"
			variant="ghost"
			size="icon"
			class="size-10 [view-transition-name:rustier-header-github]"
			rel="external"
		>
			<GithubIcon aria-hidden="true" class="size-[1.125rem]" />
		</Button>
		<ThemeToggle class="[view-transition-name:rustier-header-theme]" />
		{@render mobileMenu?.()}
	</nav>
</header>
