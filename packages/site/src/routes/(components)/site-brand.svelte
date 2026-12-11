<script lang="ts">
	import { resolve } from '$app/paths';
	import { Logo } from '#lib/ui/components/icons';

	let { prominent = false, wordmarkClass }: { prominent?: boolean; wordmarkClass?: string } =
		$props();
</script>

<a
	href={resolve('/')}
	aria-label="Rustier home"
	class={[
		'inline-flex min-h-10 min-w-10 items-center justify-center',
		prominent ? 'gap-3' : 'gap-2'
	]}
>
	<Logo
		class={['shrink-0 [view-transition-name:rustier-logo]', prominent ? 'size-9' : 'size-7']}
		viewBox="4.65 4.65 54.7 54.7"
		aria-hidden="true"
	/>
	<span
		class={[
			'font-brand [view-transition-name:rustier-wordmark]',
			prominent ? 'text-wordmark-prominent' : 'text-wordmark',
			wordmarkClass
		]}>rustier</span
	>
</a>
