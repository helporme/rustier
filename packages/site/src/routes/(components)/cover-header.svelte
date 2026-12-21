<script lang="ts" module>
	import { resolve } from '$app/paths';
	import { GithubIcon, Logo } from '#lib/ui/components/icons';

	const linkClass =
		'pointer-events-auto grid size-11 place-items-center rounded-lg hover:text-signal focus-visible:text-signal active:text-signal focus-visible:outline-print';
</script>

<header
	class="pointer-events-none fixed inset-x-0 top-0 z-10 flex h-toolbar items-center justify-between px-1 text-key sm:px-5"
>
	<a href="{resolve('/')}#home" aria-label="Rustier home" class={linkClass}>
		<Logo class="size-6 [view-transition-name:rustier-logo]" aria-hidden="true" />
	</a>
	<a
		href="https://github.com/helporme/rustier"
		aria-label="Rustier on GitHub"
		class={linkClass}
		rel="external"
	>
		<GithubIcon class="size-6 [view-transition-name:rustier-header-github]" />
	</a>
</header>
