<script lang="ts" module>
	import { resolve } from '$app/paths';
	import { GithubIcon, Logo } from '#lib/ui/components/icons';
	import type { Snippet } from 'svelte';

	const linkClass =
		'pointer-events-auto grid size-11 place-items-center rounded-lg hover:text-signal focus-visible:text-signal active:text-signal focus-visible:outline-print';
</script>

<script lang="ts">
	let { children, navigation }: { children?: Snippet; navigation?: Snippet } = $props();
</script>

<header
	class={[
		'relative z-10 flex h-toolbar shrink-0 items-center justify-between px-3 text-key sm:px-5',
		children ? 'gap-1 sm:gap-3' : 'lg:pointer-events-none lg:fixed lg:inset-x-0 lg:top-0'
	]}
>
	<a href="{resolve('/')}#home" aria-label="Rustier home" class={[linkClass, 'shrink-0']}>
		<Logo class="size-6 [view-transition-name:rustier-logo] max-lg:text-key" aria-hidden="true" />
	</a>
	{@render navigation?.()}
	{#if children}
		{@render children()}
	{:else}
		<a
			href="https://github.com/helporme/rustier"
			aria-label="Rustier on GitHub"
			class={linkClass}
			rel="external"
		>
			<GithubIcon class="size-6 [view-transition-name:rustier-header-github]" />
		</a>
	{/if}
</header>
