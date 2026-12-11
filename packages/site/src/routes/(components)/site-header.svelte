<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import { GithubIcon } from '#lib/ui/components/icons';
	import { Button } from '#lib/ui/components/button';
	import { ThemeToggle } from '#lib/ui/components/theme-toggle';
	import type { Snippet } from 'svelte';
	import SiteBrand from './site-brand.svelte';
	let {
		prominent = false,
		search,
		mobileMenu
	}: { prominent?: boolean; search?: Snippet; mobileMenu?: Snippet } = $props();
</script>

<header
	class={[
		'mx-auto flex w-full max-w-screen-2xl items-center justify-between [view-transition-name:rustier-header]',
		search ? 'h-toolbar gap-2 px-3 sm:px-6' : 'flex-wrap gap-4 px-6 py-5 lg:px-18'
	]}
>
	<SiteBrand {prominent} wordmarkClass={search ? 'hidden min-[23rem]:inline' : undefined} />
	<nav aria-label="Main navigation" class="flex items-center gap-2 text-ui font-extrabold sm:gap-4">
		{@render search?.()}
		<ThemeToggle class="[view-transition-name:rustier-header-theme]" />
		<Button
			href="https://github.com/helporme/rustier"
			aria-label="GitHub"
			title="GitHub"
			variant="ghost"
			size="icon"
			class="size-10 border-0 [view-transition-name:rustier-header-github]"
			rel="external"
		>
			<GithubIcon aria-hidden="true" class="size-4" />
		</Button>
		<Button
			href={resolve('/playground/[[slug]]', {})}
			variant="outline"
			class="hidden [view-transition-name:rustier-header-playground] md:inline-flex"
		>
			Playground <ArrowUpRight aria-hidden="true" class="size-4" />
		</Button>
		{@render mobileMenu?.()}
	</nav>
</header>
